# Writes python/*.json with the real `bo4e` package: python.py <output directory>
import datetime, decimal, pathlib, sys
from bo4e import *

D, UTC = decimal.Decimal, datetime.timezone.utc
eur = lambda x: Betrag(wert=D(x), waehrung=Waehrungscode.EUR)
documents = {
    "marktlokation": Marktlokation(
        marktlokations_id="51238696781",
        sparte=Sparte.GAS,
        energierichtung=Energierichtung.EINSP,
        bilanzierungsmethode=Bilanzierungsmethode.PAUSCHAL,
        netzebene=Netzebene.NSP,
        lokationsadresse=Adresse(postleitzahl="10115", ort="Berlin", strasse="Unter den Linden", hausnummer="1"),
    ),
    "messlokation": Messlokation(messlokations_id="DE0000000000000000000000000000001", sparte=Sparte.STROM),
    "vertrag": Vertrag(
        vertragsnummer="V-2025-001",
        sparte=Sparte.STROM,
        vertragsart=Vertragsart.ENERGIELIEFERVERTRAG,
        vertragsbeginn=datetime.datetime(2025, 1, 1, tzinfo=UTC),
    ),
    "rechnung": Rechnung(
        rechnungsnummer="R-2025-0042",
        rechnungsdatum=datetime.datetime(2025, 2, 3, 10, 30, tzinfo=UTC),
        faelligkeitsdatum=datetime.datetime(2025, 2, 17, tzinfo=UTC),
        rechnungsperiode=Zeitraum(startdatum=datetime.date(2025, 1, 1), enddatum=datetime.date(2025, 1, 31)),
        gesamtnetto=eur("100.00"),
        gesamtsteuer=eur("19.00"),
        gesamtbrutto=eur("119.00"),
        rechnungspositionen=[
            Rechnungsposition(
                positionsnummer=1,
                positions_menge=Menge(wert=D("1E+2"), einheit=Mengeneinheit.KWH),
                einzelpreis=Preis(wert=D("1.00"), einheit=Waehrungseinheit.EUR, bezugswert=Mengeneinheit.KWH),
                gesamtpreis=eur("100.00"),
            )
        ],
    ),
}
out = pathlib.Path(sys.argv[1])
for name, document in documents.items():
    (out / f"{name}.json").write_text(document.model_dump_json(by_alias=True, indent=2) + "\n")
