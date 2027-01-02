# Writes python/types.json with the real `bo4e` package: one document of every BO
# and COM, every field filled. python_types.py <output directory>
#
# python_types.py --read <file> reads a file with the same documents back, as
# written by the test `every_python_type_is_read_and_written_alike`, and compares.
import datetime, decimal, enum, json, pathlib, sys, types, typing

import bo4e
from pydantic import AwareDatetime, BaseModel

MP_ID, EIC, MALO = "9900000000003", "10YDE-EON------1", "51238696781"
MELO, SR_ID, OBIS = "DE0000000000000000000000000000001", "C1234567893", "1-0:1.8.0"
# Fields that hold an identifier, by name or by type and name. Others hold "text".
IDENTIFIERS = {
    "marktlokations_id": MALO,
    "messlokations_id": MELO,
    "netzlokations_id": "E1234567891",
    "steuerbare_ressource_id": SR_ID,
    "technische_ressource_id": "D1234567892",
    "zugeordnete_steuerbare_ressource_id": SR_ID,
    "zugeordnete_marktlokation_id": MALO,
    "vorgelagerte_messlokation_id": MELO,
    "regelzone_eic": EIC,
    "gebietcode_eic": EIC,
    "bilanzierungsgebiet_eic": EIC,
    "Marktlokation.marktgebiet": EIC,
    "Marktlokation.regelzone": EIC,
    "rollencodenummer": MP_ID,
    "grundversorgercodenr": MP_ID,
    "netzbetreibercodenr": MP_ID,
    "grundzustaendiger_msb_codenr": MP_ID,
    "grundzustaendiger_msbim_codenr": MP_ID,
    "zugeordnete_msb_codenummer": MP_ID,
    "obis_kennzahl": OBIS,
    "obiskennzahl": OBIS,
}
INSTANT = datetime.datetime(2026, 3, 29, 1, 30, tzinfo=datetime.timezone.utc)
PRIMITIVES = {
    bool: True,
    int: 7,
    decimal.Decimal: decimal.Decimal("12.340"),
    datetime.date: datetime.date(2026, 3, 29),
    datetime.datetime: INSTANT,
    AwareDatetime: INSTANT,
    datetime.time: datetime.time(6, 0, tzinfo=datetime.timezone.utc),
    datetime.timedelta: datetime.timedelta(minutes=15),
    typing.Any: "text",
}
BASES = ("COM", "Geschaeftsobjekt")
MODELS = {
    name: model
    for name, model in sorted(vars(bo4e).items())
    if isinstance(model, type)
    and issubclass(model, BaseModel)
    and name not in BASES
    and not name.startswith("_")
}


def value(annotation, owner, name, nested):
    args = typing.get_args(annotation)
    origin = typing.get_origin(annotation)
    if origin in (typing.Union, types.UnionType):
        return value(next(a for a in args if a is not type(None)), owner, name, nested)
    if origin is list:
        item = value(args[0], owner, name, nested)
        return None if item is None else [item]
    if annotation in PRIMITIVES:
        return PRIMITIVES[annotation]
    if annotation is str:
        return IDENTIFIERS.get(f"{owner}.{name}") or IDENTIFIERS.get(name, "text")
    if issubclass(annotation, enum.Enum):
        return list(annotation)[-1]
    if issubclass(annotation, BaseModel):
        # One level deep: the nested types have documents of their own.
        return None if nested else filled(annotation, nested=True)
    raise TypeError(f"{owner}.{name}: {annotation}")


def filled(model, nested=False):
    fields = {
        name: value(field.annotation, model.__name__, name, nested)
        for name, field in model.model_fields.items()
        if name not in ("typ", "version")
    }
    return model(**{name: v for name, v in fields.items() if v is not None})


if sys.argv[1] == "--read":
    documents = json.loads(pathlib.Path(sys.argv[2]).read_text())
    assert documents.keys() == MODELS.keys()
    for name, model in MODELS.items():
        assert model.model_validate(documents[name]) == filled(model), name
    print(f"{len(MODELS)} types read, all equal")
else:
    documents = {n: json.loads(filled(m).model_dump_json(by_alias=True)) for n, m in MODELS.items()}
    text = json.dumps(documents, ensure_ascii=False, indent=1)
    (pathlib.Path(sys.argv[1]) / "types.json").write_text(text + "\n")
