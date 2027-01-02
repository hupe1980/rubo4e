use anyhow::{Context as _, Result};
use heck::ToUpperCamelCase;
use std::collections::{BTreeMap, HashSet};

use crate::ast::{EnumNode, Field, FieldType, PrimitiveType, SchemaNode, StructKind, StructNode};
use crate::naming::{needs_non_camel_case_allow, screaming_to_camel};

// ─── AnyBo emission ──────────────────────────────────────────────────────────

/// One BO type as `AnyBo` needs it: the Rust struct name and the `_typ` wire
/// string that selects it during dispatch.
struct BoDispatch {
    rust_name: String,
    typ_wire: String,
}

/// Emits the `AnyBo` sum type for a given schema version.
///
/// `bos` must be sorted by `rust_name` and contain every BO type in the version.
fn emit_any_bo(bos: &[BoDispatch]) -> String {
    if bos.is_empty() {
        return String::new();
    }
    // One line of Rust per business object.
    let each = |f: &dyn Fn(&str, &str) -> String| -> String {
        bos.iter()
            .map(|bo| f(&bo.rust_name, &bo.typ_wire))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let variants = each(&|n, _| format!("/// A [`{n}`].\n{n}(Box<{n}>),"));
    let types = each(&|n, _| format!("AnyBo::{n}(_) => <{n} as Bo4eTyped>::TYP_WIRE,"));
    let from = each(&|n, _| {
        format!(
            "impl From<{n}> for AnyBo {{ fn from(v: {n}) -> Self {{ AnyBo::{n}(Box::new(v)) }} }}\n\
             impl From<Box<{n}>> for AnyBo {{ fn from(v: Box<{n}>) -> Self {{ AnyBo::{n}(v) }} }}"
        )
    });
    let serialize = each(&|n, _| format!("AnyBo::{n}(v) => v.serialize(s),"));
    let decode = each(&|n, typ| format!("\"{typ}\" => source.read::<{n}>().map(Into::into),"));
    let from_value = each(&|n, typ| {
        format!("\"{typ}\" => {n}::deserialize(data).map(Into::into).map_err(D::Error::custom),")
    });
    let strict = each(&|n, _| {
        format!("AnyBo::{n}(v) => crate::Bo4eStrict::collect_unknown_enums(&**v, path, out),")
    });
    let validate = each(&|n, _| {
        format!("AnyBo::{n}(v) => garde::Validate::validate_into(&**v, ctx, parent, report),")
    });
    let extensions = each(&|n, _| {
        format!("AnyBo::{n}(v) => crate::json::Bo4eExtensions::collect_extension_paths(&**v, path, out),")
    });

    format!(
        r##"
/// Any BO4E Geschäftsobjekt, for documents whose type is known only once `_typ`
/// has been read.
///
/// ```
/// # #[cfg(feature = "json")] {{
/// use rubo4e::{{current::AnyBo, json::Bo4eJsonExt}};
///
/// let text = r#"{{"_typ":"MARKTLOKATION","marktlokationsId":"51238696781"}}"#;
/// let AnyBo::Marktlokation(malo) = AnyBo::from_json(text).unwrap() else {{
///     panic!("expected a Marktlokation")
/// }};
/// assert!(malo.marktlokations_id.is_some());
/// # }}
/// ```
///
/// A document without `_typ` is refused. One with a `_typ` this schema does not
/// define is kept whole as `Unknown`.
///
/// `from_json` reads the concrete type straight from the text. Plain serde has to
/// build a `serde_json::Value` first.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(not(feature = "json"), derive(Eq, Hash))]
#[non_exhaustive]
pub enum AnyBo {{
    {variants}
    /// A document of a type this schema does not define.
    #[cfg(feature = "json")]
    Unknown {{
        /// What the document states as `_typ`.
        typ: String,
        /// The whole document, `_typ` included.
        data: serde_json::Value,
    }},
}}

impl AnyBo {{
    /// The type of this object. `Unknown` carries the `_typ` it stated.
    #[must_use]
    pub fn bo_type(&self) -> BoTyp {{
        BoTyp::from_wire_lenient(self.typ_wire())
    }}

    /// The `_typ` of this object on the wire.
    #[must_use]
    pub fn typ_wire(&self) -> &str {{
        match self {{
            {types}
            #[cfg(feature = "json")]
            AnyBo::Unknown {{ typ, .. }} => typ,
        }}
    }}
}}

{from}

#[cfg(feature = "serde")]
impl serde::Serialize for AnyBo {{
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {{
        match self {{
            {serialize}
            #[cfg(feature = "json")]
            AnyBo::Unknown {{ data, .. }} => data.serialize(s),
        }}
    }}
}}

#[cfg(feature = "json")]
impl<'de> serde::Deserialize<'de> for AnyBo {{
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {{
        use serde::de::Error as _;
        let data = crate::json::value::deserialize(d)?;
        let typ = match &data {{
            serde_json::Value::Object(map) => map.get("_typ").and_then(|t| t.as_str()),
            _ => return Err(D::Error::custom("expected a BO4E object")),
        }};
        let Some(typ) = typ.map(str::to_owned) else {{
            return Err(D::Error::custom("the document states no `_typ`"));
        }};
        match typ.as_str() {{
            {from_value}
            _ => Ok(AnyBo::Unknown {{ typ, data }}),
        }}
    }}
}}

#[cfg(feature = "json")]
impl crate::json::sealed::Sealed for AnyBo {{
    const EXPECTED_TYP: Option<&'static str> = None;
    fn stated_typ(&self) -> Option<&str> {{
        Some(self.typ_wire())
    }}
    fn decode(source: crate::json::Source<'_>) -> Result<Self, crate::json::JsonError> {{
        let typ = source.typ()?;
        match typ.as_str() {{
            {decode}
            _ => Ok(AnyBo::Unknown {{ typ, data: source.read_any()? }}),
        }}
    }}
}}
#[cfg(feature = "json")]
impl crate::json::Bo4eJsonExt for AnyBo {{}}

/// A type this schema does not define is reported as `_typ`.
impl crate::Bo4eStrict for AnyBo {{
    fn collect_unknown_enums(&self, path: &crate::strict::Path<'_>, out: &mut Vec<crate::strict::UnknownEnumValue>) {{
        match self {{
            {strict}
            #[cfg(feature = "json")]
            AnyBo::Unknown {{ typ, .. }} => out.push(crate::strict::UnknownEnumValue::new(
                &path.field("_typ"), typ,
            )),
        }}
    }}
}}

/// A document of a type this schema does not define has no rules to break.
#[cfg(feature = "validate")]
impl garde::Validate for AnyBo {{
    type Context = ();
    fn validate_into(
        &self,
        ctx: &(),
        parent: &mut dyn FnMut() -> garde::Path,
        report: &mut garde::Report,
    ) {{
        match self {{
            {validate}
            #[cfg(feature = "json")]
            AnyBo::Unknown {{ .. }} => {{}}
        }}
    }}
}}

/// A type this schema does not define has no fields to compare with, so it is
/// reported as `_typ` instead of passing as clean.
#[cfg(feature = "json")]
impl crate::json::Bo4eExtensions for AnyBo {{
    fn collect_extension_paths(&self, path: &crate::strict::Path<'_>, out: &mut Vec<String>) {{
        match self {{
            {extensions}
            AnyBo::Unknown {{ .. }} => out.push(path.field("_typ").to_string()),
        }}
    }}
}}
"##
    )
}

// ─── Discriminant naming ─────────────────────────────────────────────────────

/// Maps each `BoTyp` / `ComTyp` wire value to the Rust name of the struct it
/// identifies.
///
/// Those two enums are the one place where a SCREAMING_SNAKE_CASE value has a
/// *known* word split: `"PREISBLATTKONZESSIONSABGABE"` is the discriminant of the
/// `PreisblattKonzessionsabgabe` schema in the same release, so the variant can
/// take that name instead of the `Preisblattkonzessionsabgabe` a mechanical
/// conversion gives.
///
/// Values with no corresponding schema (`GESCHAEFTSOBJEKT`,
/// `NETZNUTZUNGSRECHNUNG`, `PREISBLATTUMLAGEN` — discriminants BO4E declares
/// without shipping a type) fall back to [`screaming_to_camel`].
#[derive(Debug, Default)]
pub struct DiscriminantNames {
    bo: BTreeMap<String, String>,
    com: BTreeMap<String, String>,
}

impl DiscriminantNames {
    /// Builds the registry from every struct node in a schema release.
    pub fn from_nodes(nodes: &[SchemaNode]) -> Self {
        let mut names = Self::default();
        for node in nodes.iter().filter_map(SchemaNode::as_struct) {
            let Some(wire) = &node.typ_const else {
                continue;
            };
            let table = match node.kind {
                StructKind::Bo => &mut names.bo,
                StructKind::Com => &mut names.com,
            };
            table.insert(wire.clone(), node.name.to_upper_camel_case());
        }
        names
    }

    /// Returns the Rust variant name for `wire` in the enum called `enum_name`.
    fn variant(&self, enum_name: &str, wire: &str) -> String {
        let table = match enum_name {
            "BoTyp" => Some(&self.bo),
            "ComTyp" => Some(&self.com),
            _ => None,
        };
        table
            .and_then(|t| t.get(wire))
            .cloned()
            .unwrap_or_else(|| screaming_to_camel(wire))
    }
}

// ─── Public API ───────────────────────────────────────────────────────────────

/// Emits the Rust source file for a single schema node.
/// Returns `(filename, source_code)`.
///
/// `schema_version` is the full schema version tag, e.g. `"v202607.0.0"`, used to
/// populate [`Bo4eTyped::SCHEMA_VERSION`] on generated types.  The `_typ` and
/// `_version` values written into the JSON come from the schema itself, not from
/// this tag.
pub fn emit_node(
    node: &SchemaNode,
    schema_version: &str,
    names: &DiscriminantNames,
) -> Result<(String, String)> {
    // Normalize the type name to UpperCamelCase so it matches the type references
    // produced by the inference module (which also calls to_upper_camel_case() on
    // $ref-derived names like "BDEWArtikelnummer" → "BdewArtikelnummer").
    let rust_name = node.name().to_upper_camel_case();
    let source = match node {
        SchemaNode::Struct(st) => emit_struct(&rust_name, st, schema_version, names),
        SchemaNode::Enum(en) => {
            let mut en2 = en.clone();
            en2.name = rust_name.clone();
            emit_enum(&en2, names)
        }
    }?;
    let filename = format!("{}.rs", heck::AsSnakeCase(&rust_name));
    Ok((filename, source))
}

/// Emits a `mod.rs` that re-exports every node name in `nodes` and re-exports
/// the crate-level discriminant traits so struct files can implement them.
///
/// `schema_version` is passed through for completeness but is not currently
/// used in the `mod.rs` body (the trait lives in `src/lib.rs`).
pub fn emit_mod_rs(nodes: &[SchemaNode], _schema_version: &str) -> Result<String> {
    let mut s = String::new();
    // Sort alphabetically so mod.rs is stable regardless of how the schema
    // parser enumerates JSON Schema files (directory traversal order varies
    // across platforms and filesystems).
    let mut sorted_nodes: Vec<&SchemaNode> = nodes.iter().collect();
    sorted_nodes.sort_by_key(|n| n.name().to_upper_camel_case());
    for node in &sorted_nodes {
        let rust_name = node.name().to_upper_camel_case();
        let mod_name = heck::AsSnakeCase(&rust_name).to_string();
        s.push_str(&format!("pub mod {mod_name};\n"));
    }
    s.push('\n');
    for node in &sorted_nodes {
        let rust_name = node.name().to_upper_camel_case();
        let mod_name = heck::AsSnakeCase(&rust_name).to_string();
        s.push_str(&format!("pub use {mod_name}::{rust_name};\n"));
    }
    // ── Discriminant-trait re-exports ─────────────────────────────────────────
    s.push_str(
        "// Re-exported so the struct files can name the traits they implement.\n         pub use crate::{Bo4eComponent, Bo4eObject, Bo4eTyped};\n",
    );

    // ── AnyBo: heterogeneous dispatch enum ───────────────────────────────────
    let bos: Vec<BoDispatch> = sorted_nodes
        .iter()
        .filter_map(|n| n.as_struct())
        .filter(|st| st.kind.is_bo())
        .map(|st| BoDispatch {
            rust_name: st.name.to_upper_camel_case(),
            // Dispatch on the discriminant the schema declares, not on an
            // upper-cased struct name that only happens to agree with it.
            typ_wire: st
                .typ_const
                .clone()
                .unwrap_or_else(|| st.name.to_ascii_uppercase()),
        })
        .collect();
    s.push_str(&emit_any_bo(&bos));

    format_source(s)
}

// ─── Field helpers ────────────────────────────────────────────────────────────

/// Whether a field's type has validation rules of its own, and so should be
/// dived into by `garde`.
///
/// True for every nested BO / COM (each carries its own `derive(Validate)`, and
/// possibly a cross-field validator). False for scalars, enums and identifiers,
/// which have nothing left to check. `Array` is transparent — a `Vec<T>` dives if `T` does.
fn field_carries_validation(ft: &FieldType) -> bool {
    match ft {
        FieldType::Bo(_) | FieldType::Com(_) => true,
        FieldType::Array(inner) => field_carries_validation(inner),
        FieldType::Identifier(_)
        | FieldType::BoEnum(_)
        | FieldType::Primitive(_)
        | FieldType::JsonValue => false,
    }
}

// ─── Struct emission ──────────────────────────────────────────────────────────

/// Collects the set of sibling type names (exported by the version `mod.rs`)
/// that a generated struct file must explicitly import from `super`.
///
/// Returned names are sorted and deduplicated.  The struct's own name is never
/// included — it is being *defined*, not imported.
fn collect_sibling_imports(name: &str, node: &StructNode) -> Vec<String> {
    let mut set = HashSet::new();

    // A struct with a `_typ` needs its discriminant enum, `Bo4eTyped`, and the
    // marker trait for its kind.  `ZusatzAttribut` — the one schema with no
    // `_typ` — needs none of them.
    if node.fields.iter().any(|f| f.name == "_typ") {
        set.insert(node.kind.typ_enum().to_string());
        set.insert("Bo4eTyped".to_string());
        set.insert(
            if node.kind.is_bo() {
                "Bo4eObject"
            } else {
                "Bo4eComponent"
            }
            .to_string(),
        );
    } else if node.kind.is_bo() {
        // A BO always names `BoTyp` in its field definition.
        set.insert("BoTyp".to_string());
    }

    // Walk field types to discover referenced sibling BO/COM/enum names.
    for field in &node.fields {
        collect_field_type_names(&field.field_type, &mut set);
    }

    // Never import the type being defined (its name is already normalized by emit_node).
    set.remove(name);

    let mut v: Vec<String> = set.into_iter().collect();
    v.sort();
    v
}

/// Recursive helper: adds referenced sibling type names to `out`.
///
/// Names are normalized to `UpperCamelCase` to match the identifiers used in the
/// generated Rust code (same normalization applied by `field_type_to_rust`).
fn collect_field_type_names(ft: &FieldType, out: &mut HashSet<String>) {
    match ft {
        FieldType::Bo(n) | FieldType::Com(n) | FieldType::BoEnum(n) => {
            out.insert(n.to_upper_camel_case());
        }
        FieldType::Array(inner) => collect_field_type_names(inner, out),
        FieldType::Identifier(_) | FieldType::Primitive(_) | FieldType::JsonValue => {}
    }
}

/// Everything the emitter needs to know about a struct's BO4E metadata fields
/// (`_typ` and `_version`), resolved once from the schema.
struct Metadata<'a> {
    /// Rust name of the discriminant enum (`BoTyp` / `ComTyp`), when this struct
    /// has a `_typ` field.
    typ_enum: Option<&'static str>,
    /// The `BoTyp::X` / `ComTyp::X` path this struct's `_typ` is pinned to.
    typ_path: Option<String>,
    /// The raw `_typ` wire value (e.g. `"MARKTLOKATION"`), when it has that field.
    typ_wire: Option<&'a str>,
    /// The `_version` wire value this schema declares, when it has that field.
    version: Option<&'a str>,
}

impl<'a> Metadata<'a> {
    fn resolve(node: &'a StructNode, names: &DiscriminantNames) -> Self {
        let has_typ = node.fields.iter().any(|f| f.name == "_typ");
        let typ_enum = has_typ.then(|| node.kind.typ_enum());
        let typ_path = typ_enum.zip(node.typ_const.as_deref()).map(|(en, wire)| {
            let variant = names.variant(en, wire);
            format!("{en}::{variant}")
        });
        let typ_wire = has_typ.then_some(node.typ_const.as_deref()).flatten();
        let version = node
            .fields
            .iter()
            .any(|f| f.name == "_version")
            .then_some(node.version_default.as_deref())
            .flatten();
        Self {
            typ_enum,
            typ_path,
            typ_wire,
            version,
        }
    }

    /// Whether the emitter writes a hand-rolled `Default` instead of deriving it.
    ///
    /// A generated `Default` pre-fills the two BO4E metadata fields the schema
    /// pins statically, `_typ` and `_version`, which every implementation stamps
    /// on every BO *and* COM.
    fn emits_custom_default(&self) -> bool {
        self.typ_path.is_some() || self.version.is_some()
    }
}

fn emit_struct(
    name: &str,
    node: &StructNode,
    schema_version: &str,
    names: &DiscriminantNames,
) -> Result<String> {
    // Metadata first, so that a reader meets `_typ` before anything else.
    let mut fields = node.fields.clone();
    fields.sort_by_key(|f| match f.name.as_str() {
        "_typ" => 0,
        "_version" => 1,
        "_id" => 2,
        _ => 3,
    });
    let fields = &fields[..];
    let is_bo = node.kind.is_bo();
    let meta = Metadata::resolve(node, names);

    let mut s = String::new();
    // Emit explicit imports of all sibling types actually referenced by this struct.
    // Avoids the wildcarded `use super::*` (with its suppressed unused-import warning)
    // and makes cross-references visible to tools (rustdoc, IDEs, cargo check).
    let imports = collect_sibling_imports(name, node);
    if !imports.is_empty() {
        s.push_str(&format!("use super::{{{}}};\n\n", imports.join(", ")));
    }

    emit_struct_derives(&mut s, &meta, fields, name, schema_version);

    // Doc comment: strip RST directives (from BO4E Python docs) and convert to Markdown.
    if let Some(doc) = node.description.as_deref() {
        for line in clean_description(doc).lines() {
            s.push_str(&format!("/// {}\n", line));
        }
    }

    s.push_str(&format!("pub struct {name} {{\n"));

    for field in fields {
        // Replace the raw `_typ` property with the typed discriminant enum.
        if field.name == "_typ" {
            let Some(typ_enum) = meta.typ_enum else {
                continue;
            };
            match &meta.typ_path {
                Some(path) => s.push_str(&format!(
                    "    /// BO4E type discriminant — always `{path}` for this struct.\n"
                )),
                None => s.push_str("    /// BO4E type discriminant for this struct.\n"),
            }
            s.push_str("    #[cfg_attr(feature = \"serde\", serde(rename = \"_typ\"))]\n");
            s.push_str(
                "    #[cfg_attr(feature = \"serde\", serde(skip_serializing_if = \"Option::is_none\"))]\n",
            );
            match &meta.typ_path {
                // The discriminant is fixed by the schema, so the builder stamps
                // it and offers no setter — a caller cannot make it disagree.
                Some(path) => s.push_str(&format!(
                    "    #[cfg_attr(feature = \"builder\", builder(default = Some({path}), setter(skip)))]\n"
                )),
                None => s.push_str(
                    "    #[cfg_attr(feature = \"builder\", builder(default, setter(into)))]\n",
                ),
            }
            s.push_str(&format!("    pub typ: Option<{typ_enum}>,\n"));
        } else {
            emit_field(&mut s, field, &meta, names);
        }
    }

    emit_extension_field(&mut s);
    s.push_str("}\n");

    if meta.emits_custom_default() {
        emit_default_impl(&mut s, name, fields, &meta, names);
    }

    for field in fields {
        if let Some(default) = default_expression(field, names) {
            s.push_str(&format!(
                "#[cfg(feature = \"serde\")]\nfn default_{}() -> {} {{ Some({default}) }}\n",
                field.rust_name,
                field_type_to_rust(&field.field_type, true)
            ));
        }
    }
    emit_struct_impls(&mut s, name, is_bo, &meta, schema_version, fields);

    format_source(s)
}

/// Emits the `#[derive(...)]` and `#[cfg_attr(...)]` attribute block for a struct.
fn emit_struct_derives(
    s: &mut String,
    meta: &Metadata<'_>,
    fields: &[Field],
    name: &str,
    schema_version: &str,
) {
    // Types with schema-pinned metadata omit `Default` here; a handwritten impl
    // is emitted below.  Structs with a required field get neither: see
    // `Metadata::emits_custom_default`.
    let has_metadata = meta.typ_path.is_some() || meta.version.is_some();
    if has_metadata {
        s.push_str("#[derive(Debug, Clone, PartialEq)]\n");
    } else {
        s.push_str("#[derive(Debug, Clone, PartialEq, Default)]\n");
    }
    // `Eq` + `Hash` together, or neither: a `Hash` impl is only useful on a type
    // that is also `Eq`, because that is what `HashMap` / `HashSet` keys require.
    //
    // Both are blocked by the same thing — `serde_json::Value`, which reaches a
    // generated struct twice when `json` is on: inside `LimitedExtensionMap`
    // (`_additional`) and as `ZusatzAttribut::wert`.  `Value` is neither `Eq` nor
    // `Hash` because it wraps `f64`.  With `json` off, both of those degrade to a
    // ZST stub and a `String`, and every remaining field type (`String`, `bool`,
    // `i64`, `Decimal`, `time::Date`, `time::OffsetDateTime`, the identifiers, and
    // the generated enums) is `Eq + Hash` — so the whole tree is.
    s.push_str("#[cfg_attr(not(feature = \"json\"), derive(Eq, Hash))]\n");
    s.push_str("#[cfg_attr(feature = \"serde\", derive(serde::Serialize, serde::Deserialize))]\n");
    s.push_str("#[cfg_attr(feature = \"builder\", derive(typed_builder::TypedBuilder))]\n");
    s.push_str("#[cfg_attr(feature = \"validate\", derive(garde::Validate))]\n");
    // allow_unvalidated: fields without an explicit #[garde(...)] attribute are
    // implicitly accepted.  Identifier and nested BO/COM fields get
    // #[garde(dive)] — see `field_carries_validation`.
    s.push_str("#[cfg_attr(feature = \"validate\", garde(allow_unvalidated))]\n");
    s.push_str("#[cfg_attr(feature = \"schemars\", derive(schemars::JsonSchema))]\n");
    s.push_str("#[cfg_attr(feature = \"utoipa\", derive(utoipa::ToSchema))]\n");
    // Cross-field validators for types with non-trivial business rules.
    // The path is versioned so every emitted schema series gets correct impls.
    let ver = schema_version.split('.').next().unwrap_or(schema_version);
    // One attribute per rule, so that each reports on its own.
    for (validator, needs) in cross_field_validators(name) {
        let needs = needs.map_or(String::new(), |f| format!(", feature = \"{f}\""));
        s.push_str(&format!(
            "#[cfg_attr(all(feature = \"validate\", feature = \"versioned\"{needs}), \
             garde(custom(crate::validation::{ver}::{validator})))]\n"
        ));
    }
    let _ = fields;
}

/// Emits the `_additional` extension-data field declaration.
fn emit_extension_field(s: &mut String) {
    // Extension data: captures unknown JSON fields for transparent round-trip
    // preservation.  Gated on `json` because it requires `serde_json::Value`.
    //
    // Single `_additional` field using a cfg-adaptive type rather than
    // two cfg-gated duplicate declarations.  When `json` is on this is the real
    // `LimitedExtensionMap`; when off it is the ZST stub — same field name, same
    // serde skip/flatten semantics, no cfg branch in struct body.
    s.push_str("    /// Unknown JSON fields captured during deserialization for round-trip preservation.\n");
    s.push_str("    /// `None` when no unknown fields were present (zero heap allocation).\n");
    s.push_str("    #[cfg_attr(feature = \"json\", serde(flatten))]\n");
    s.push_str("    #[cfg_attr(feature = \"json\", serde(skip_serializing_if = \"crate::json::ext_map_is_empty\"))]\n");
    s.push_str("    #[cfg_attr(not(feature = \"json\"), serde(skip))]\n");
    s.push_str("    #[cfg_attr(feature = \"builder\", builder(default, setter(skip)))]\n");
    // #[doc(hidden)] keeps the field out of rustdoc while making it `pub` so that
    // external crates can use functional-update syntax (`..Default::default()`).
    // The leading underscore signals that direct mutation is discouraged.
    s.push_str("    #[doc(hidden)]\n");
    s.push_str("    pub _additional: crate::LimitedExtensionMap,\n");
}

/// Emits a `Default` impl that pre-fills the BO4E metadata fields.
///
/// `Default::default()` has to serialize to the same JSON the Python, Go, and
/// .NET implementations emit for an equivalently empty object, and all of them
/// stamp `_typ` and `_version` on every BO **and** every COM.
///
/// Every other field is `Default::default()`, exactly as the derive would have
/// produced, so this impl compiles wherever the derive did.
fn emit_default_impl(
    s: &mut String,
    name: &str,
    fields: &[Field],
    meta: &Metadata<'_>,
    names: &DiscriminantNames,
) {
    s.push_str(&format!(
        "\nimpl Default for {name} {{\n    fn default() -> Self {{\n        Self {{\n"
    ));
    for field in fields {
        let value = match field.name.as_str() {
            "_typ" => match &meta.typ_path {
                Some(path) => format!("Some({path})"),
                None => "Default::default()".to_owned(),
            },
            "_version" => match meta.version {
                Some(v) => format!("Some({v:?}.to_owned())"),
                None => "Default::default()".to_owned(),
            },
            _ => match default_expression(field, names) {
                Some(value) => format!("Some({value})"),
                None => "Default::default()".to_owned(),
            },
        };
        s.push_str(&format!("            {}: {value},\n", field.rust_name));
    }
    s.push_str("            _additional: Default::default(),\n");
    s.push_str("        }\n    }\n}\n");
}

/// Emits the recursive `Bo4eStrict` walker for a struct.
///
/// The generated `collect_unknown_enums` descends into every enum, BO, and COM
/// field (through `Option`s and `Vec`s), recording the JSON-path of any enum that
/// decoded to its `Unknown` catch-all.  Scalar / identifier / date / decimal /
/// raw-JSON fields carry no schema enum and are skipped, so the walker body is
/// identical regardless of the `time` / `decimal` / `json` feature set.
fn emit_strict_struct_impl(s: &mut String, name: &str, fields: &[Field]) {
    let mut stmts: Vec<String> = Vec::new();
    for field in fields {
        if let Some(stmt) = strict_field_stmt(field) {
            stmts.push(stmt);
        }
    }
    s.push_str(&format!("\nimpl crate::Bo4eStrict for {name} {{\n"));
    if stmts.is_empty() {
        // No enum/BO/COM fields to descend into — `path`/`out` would be unused.
        s.push_str("    #[allow(unused_variables)]\n");
        s.push_str("    fn collect_unknown_enums(&self, path: &crate::strict::Path<'_>, out: &mut Vec<crate::strict::UnknownEnumValue>) {}\n");
    } else {
        s.push_str("    fn collect_unknown_enums(&self, path: &crate::strict::Path<'_>, out: &mut Vec<crate::strict::UnknownEnumValue>) {\n");
        for stmt in &stmts {
            s.push_str("        ");
            s.push_str(stmt);
            s.push('\n');
        }
        s.push_str("    }\n");
    }
    s.push_str("}\n");
}

/// Returns the recursion statement for one struct field, or `None` when the field
/// carries no descendable schema type (scalar, identifier, date, decimal, JSON).
fn strict_field_stmt(field: &Field) -> Option<String> {
    // A component that states another type was not written for this schema.
    if field.name == "_typ" {
        return Some(
            "if let Some(typ) = self.typ.as_ref().filter(|t| **t != Self::TYP) { \
             out.push(crate::strict::UnknownEnumValue::new(&path.field(\"_typ\"), typ.as_wire())); }"
                .to_owned(),
        );
    }
    // Whether this schema type is one the walker can descend into at all.
    fn descendable(ft: &FieldType) -> bool {
        matches!(
            ft,
            FieldType::Bo(_) | FieldType::Com(_) | FieldType::BoEnum(_)
        )
    }
    let json = &field.name; // BO4E wire (camelCase) name for the reported path
    let rust = &field.rust_name; // struct accessor
                                 // `Bo4eStrict::collect_unknown_enums` takes `&self`, and BO references are
                                 // boxed, so each emitted expression must resolve to exactly `&impl Bo4eStrict`:
                                 //   BO field  `Box<T>`  → `&**` ;  COM/enum field `T` → `&` ;
                                 //   `Vec` element from `.iter()` is already `&E`  → `item` (or `&**item` for BO).
    match &field.field_type {
        FieldType::Array(inner) if descendable(inner) => {
            let elem = if matches!(inner.as_ref(), FieldType::Bo(_)) {
                "&**item"
            } else {
                "item"
            };
            let loop_body = format!(
                "let child = path.field(\"{json}\"); \
                 for (i, item) in items.iter().enumerate() {{ \
                 crate::Bo4eStrict::collect_unknown_enums({elem}, &child.index(i), out); }}"
            );
            Some(format!(
                "if let Some(items) = &self.{rust} {{ {loop_body} }}"
            ))
        }
        other if descendable(other) => {
            let is_bo = matches!(other, FieldType::Bo(_));
            // `v` from `if let Some(v) = &self.f` is `&Inner`; a BO is `&Box<T>`.
            let expr = if is_bo { "&**v" } else { "v" };
            Some(format!(
                    "if let Some(v) = &self.{rust} {{ crate::Bo4eStrict::collect_unknown_enums({expr}, &path.field(\"{json}\"), out); }}"
                ))
        }
        _ => None,
    }
}

/// Emits the recursive `Bo4eExtensions` walker for a struct.
///
/// The generated `collect_extension_paths` reports every key this struct's
/// `_additional` map holds, then descends into every nested BO and COM (through
/// `Option`s and `Vec`s) and does the same there. Enums are skipped: they carry
/// no fields, so they carry no extension data.
///
/// The whole impl is gated on `json`. Without it `_additional` is a zero-sized
/// stub and serde simply drops an unknown key, so there is nothing left to
/// report and a check that answered "clean" would be lying.
fn emit_extensions_struct_impl(s: &mut String, name: &str, fields: &[Field]) {
    let stmts: Vec<String> = fields.iter().filter_map(extensions_field_stmt).collect();

    s.push_str("#[cfg(feature = \"json\")]\n");
    s.push_str(&format!("impl crate::json::Bo4eExtensions for {name} {{\n"));
    s.push_str("    fn collect_extension_paths(&self, path: &crate::strict::Path<'_>, out: &mut Vec<String>) {\n");
    s.push_str("        for key in self._additional.keys() {\n");
    s.push_str("            out.push(path.extension(key));\n");
    s.push_str("        }\n");
    for stmt in &stmts {
        s.push_str("        ");
        s.push_str(stmt);
        s.push('\n');
    }
    s.push_str("    }\n");
    s.push_str("}\n");
}

/// Returns the recursion statement for one struct field, or `None` when the
/// field is not a nested struct.
///
/// Mirrors [`strict_field_stmt`], minus the enum arm: an enum has no fields, so
/// it cannot hold extension data.
fn extensions_field_stmt(field: &Field) -> Option<String> {
    fn descendable(ft: &FieldType) -> bool {
        matches!(ft, FieldType::Bo(_) | FieldType::Com(_))
    }
    let json = &field.name;
    let rust = &field.rust_name;
    match &field.field_type {
        FieldType::Array(inner) if descendable(inner) => {
            let elem = if matches!(inner.as_ref(), FieldType::Bo(_)) {
                "&**item"
            } else {
                "item"
            };
            let loop_body = format!(
                "let child = path.field(\"{json}\"); \
                 for (i, item) in items.iter().enumerate() {{ \
                 crate::json::Bo4eExtensions::collect_extension_paths({elem}, &child.index(i), out); }}"
            );
            Some(format!(
                "if let Some(items) = &self.{rust} {{ {loop_body} }}"
            ))
        }
        other if descendable(other) => {
            let is_bo = matches!(other, FieldType::Bo(_));
            let expr = if is_bo { "&**v" } else { "v" };
            Some(format!(
                    "if let Some(v) = &self.{rust} {{ crate::json::Bo4eExtensions::collect_extension_paths({expr}, &path.field(\"{json}\"), out); }}"
                ))
        }
        _ => None,
    }
}

/// Emits all trait impls for a generated struct: `Bo4eTyped` and its kind
/// marker, `Bo4eJsonExt`, `Sealed`, `Bo4eExtensionData`, `Display`, and
/// `Bo4eStrict`.
fn emit_struct_impls(
    s: &mut String,
    name: &str,
    is_bo: bool,
    meta: &Metadata<'_>,
    schema_version: &str,
    fields: &[Field],
) {
    // `Bo4eTyped` — the `_typ` discriminant as constants, for every struct the
    // schema pins one on. `ZusatzAttribut` is the single BO4E schema that
    // declares no `_typ`, so it gets none of this.
    //
    // The marker beside it (`Bo4eObject` / `Bo4eComponent`) is what lets a bound
    // say "any Geschäftsobjekt" or "any component" without naming the
    // version-scoped discriminant enum.
    if let (Some(discriminant), Some(typ_enum), Some(typ_wire)) =
        (meta.typ_path.as_deref(), meta.typ_enum, meta.typ_wire)
    {
        // The BO4E release *without* the `v` the git tag prefixes it with — the
        // same string the `_version` field carries, so the two cannot disagree.
        let wire_version = meta
            .version
            .unwrap_or_else(|| schema_version.trim_start_matches('v'));
        // The series is the `YYYYMM` prefix — the granularity at which this crate
        // exposes a module, and the only part of the version a dispatcher can
        // match on without breaking every time BO4E ships a patch inside a series.
        let series = wire_version.split('.').next().unwrap_or(wire_version);
        // `TYP_WIRE` is a literal rather than `TYP.as_wire()`, because
        // `Bo4eEnum::as_wire` is a trait method and cannot run in a const
        // initializer; `tests/generated_contract.rs` pins the two together.
        s.push_str(&format!(
            "\nimpl Bo4eTyped for {name} {{\n             \x20   type Typ = {typ_enum};\n             \x20   const TYP: {typ_enum} = {discriminant};\n             \x20   const TYP_WIRE: &'static str = \"{typ_wire}\";\n             \x20   const SCHEMA_VERSION: &'static str = \"{wire_version}\";\n             \x20   const SCHEMA_SERIES: &'static str = \"{series}\";\n             }}\n"
        ));
        s.push_str(&format!(
            "impl crate::bo4e_typed_sealed::Sealed for {name} {{}}\n"
        ));

        let (marker, marker_sealed) = if is_bo {
            ("Bo4eObject", "bo4e_object_sealed")
        } else {
            ("Bo4eComponent", "bo4e_component_sealed")
        };
        s.push_str(&format!("impl {marker} for {name} {{}}\n"));
        s.push_str(&format!(
            "impl crate::{marker_sealed}::Sealed for {name} {{}}\n"
        ));
    }

    // What `Bo4eJsonExt` needs to know, and the extension fields.
    let (expected, stated) = if meta.typ_path.is_some() {
        (
            "Some(<Self as Bo4eTyped>::TYP_WIRE)",
            "self.typ.as_ref().map(|t| t.as_wire())",
        )
    } else {
        ("None", "None")
    };
    let names = fields
        .iter()
        .map(|f| format!("{:?}", f.name))
        .collect::<Vec<_>>()
        .join(", ");
    s.push_str(&format!(
        r#"
#[cfg(feature = "json")]
impl crate::json::sealed::Sealed for {name} {{
    const EXPECTED_TYP: Option<&'static str> = {expected};
    fn stated_typ(&self) -> Option<&str> {{ {stated} }}
    fn decode(source: crate::json::Source<'_>) -> Result<Self, crate::json::JsonError> {{ source.read() }}
}}
#[cfg(feature = "json")]
impl crate::json::Bo4eJsonExt for {name} {{}}
#[cfg(feature = "json")]
impl crate::json::Bo4eExtensionData for {name} {{
    const SCHEMA_FIELDS: &'static [&'static str] = &[{names}];
    fn extension_data(&self) -> &crate::LimitedExtensionMap {{ &self._additional }}
    fn extension_data_mut(&mut self) -> &mut crate::LimitedExtensionMap {{ &mut self._additional }}
}}
"#
    ));

    // std::fmt::Display: forward to compact BO4E German JSON.
    // Gated on `json` because it requires serde_json (not just serde).
    // Allows ergonomic use in log messages and `format!("{val}")` contexts.
    s.push_str("\n#[cfg(feature = \"json\")]\n");
    s.push_str(&format!("impl std::fmt::Display for {name} {{\n"));
    s.push_str("    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {\n");
    s.push_str("        match serde_json::to_string(self) {\n");
    s.push_str("            Ok(json) => f.write_str(&json),\n");
    s.push_str(&format!(
        "            Err(e) => write!(f, \"<{name}: serialization error: {{e}}>\"),\n"
    ));
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("}\n");

    // Bo4eStrict: recursive out-of-schema (Unknown) enum-*value* detection.
    emit_strict_struct_impl(s, name, fields);

    // Bo4eExtensions: the sibling walk, over out-of-schema *fields*. A decode
    // cannot detect a renamed key — serde ignores what a struct does not declare
    // and this crate keeps it in `_additional` — so a producer that checks a
    // document by round-tripping it checks nothing. This is the call that does.
    emit_extensions_struct_impl(s, name, fields);

    // HasZusatzAttribute: the field accessor pair `ZusatzAttributeExt` is
    // blanket-implemented over. Every BO4E schema declares `zusatzAttribute`
    // except `ZusatzAttribut` itself, so this is keyed on the field rather than
    // on a list of type names.
    emit_zusatz_attribute_impl(s, name, fields);
}

/// Emits `HasZusatzAttribute` for a struct that declares `zusatzAttribute`.
///
/// The field is `Option<Vec<ZusatzAttribut>>` in every schema that has it, and
/// the trait hands back both the shared and the `Option` itself, so a first write
/// can create the vector without the caller reaching for the field.
fn emit_zusatz_attribute_impl(s: &mut String, name: &str, fields: &[Field]) {
    let Some(field) = fields.iter().find(|f| f.name == "zusatzAttribute") else {
        return;
    };
    let rust = &field.rust_name;
    s.push_str(&format!(
        "\nimpl crate::zusatz_attribut::HasZusatzAttribute for {name} {{\n\
         \x20   fn zusatz_attribute_field(&self) -> Option<&Vec<ZusatzAttribut>> {{\n\
         \x20       self.{rust}.as_ref()\n\
         \x20   }}\n\
         \x20   fn zusatz_attribute_field_mut(&mut self) -> &mut Option<Vec<ZusatzAttribut>> {{\n\
         \x20       &mut self.{rust}\n\
         \x20   }}\n\
         }}\n"
    ));
}

/// Whether `ft` is a bare decimal — the shape `crate::decimal_serde` handles.
///
/// An *array* of decimals is deliberately excluded: the module's visitors read a
/// scalar, and no BO4E v202607 field has that shape. [`emit_feature_gated_field`]
/// still emits a correct `Vec<String>` fallback for one, so a future schema that
/// introduces it compiles and round-trips — just without the number-spelling
/// tolerance a scalar gets.
fn is_decimal_scalar(ft: &FieldType) -> bool {
    matches!(ft, FieldType::Primitive(PrimitiveType::Decimal))
}

/// The Rust expression for a default the schema states, such as
/// `Landescode::De`.
fn default_expression(field: &Field, names: &DiscriminantNames) -> Option<String> {
    let wire = field.default.as_deref()?;
    let FieldType::BoEnum(name) = &field.field_type else {
        return None;
    };
    let name = name.to_upper_camel_case();
    Some(format!("{name}::{}", names.variant(&name, wire)))
}

fn emit_field(s: &mut String, field: &Field, meta: &Metadata<'_>, names: &DiscriminantNames) {
    if let Some(doc) = &field.description {
        for line in clean_description(doc).lines() {
            s.push_str(&format!("    /// {}\n", line));
        }
    }

    // Always emit serde(rename) with the canonical BO4E camelCase JSON name so that
    // serialized payloads are byte-compatible with Python/Go/.NET implementations,
    // even when the Rust snake_case name happens to round-trip correctly without it.
    s.push_str(&format!(
        "    #[cfg_attr(feature = \"serde\", serde(rename = \"{}\"))]\n",
        field.name
    ));

    if let Some(default) = default_expression(field, names) {
        // Absent means the default, so `None` has to be written as `null`.
        s.push_str(&format!(
            "    #[cfg_attr(feature = \"serde\", serde(default = \"default_{}\"))]\n\
             \x20   #[cfg_attr(feature = \"builder\", builder(default = Some({default}), setter(into)))]\n",
            field.rust_name
        ));
    } else {
        // Leave the key out when there is no value, unless the schema requires it.
        if !field.always_written {
            s.push_str("    #[cfg_attr(feature = \"serde\", serde(skip_serializing_if = \"Option::is_none\"))]\n");
        }
        // Builder: `setter(into)` accepts both `T` and `Option<T>` — `T: Into<Option<T>>`
        // via `From<T> for Option<T>`, and `Option<T>: Into<Option<T>>` via identity.
        // This replaces `strip_option` and allows mapping from `Option`-valued sources
        // (e.g. EDIFACT parsing) without verbose `if let Some(v) = opt { b = b.f(v); }`.
        //
        // `_version` defaults to the schema version this module was generated from,
        // matching the Python and Go implementations, which stamp it on every BO and
        // COM.  The setter stays available so a caller re-emitting a payload received
        // under a different series can preserve its provenance.
        match (field.name.as_str(), meta.version) {
            ("_version", Some(v)) => s.push_str(&format!(
                "    #[cfg_attr(feature = \"builder\", builder(default = Some({v:?}.to_owned()), setter(into)))]\n"
            )),
            _ => s.push_str(
                "    #[cfg_attr(feature = \"builder\", builder(default, setter(into)))]\n",
            ),
        }
    }

    // garde: dive into every nested BO / COM, so `.validate()` covers the tree.
    //
    // `garde` supplies the `Validate` impls for `Option`, `Vec`, and `Box`, so
    // one `dive` reaches through `Option<Vec<Box<T>>>`. Enums and scalars carry
    // no rules. A self-referential type (`Marktlokation` → `Lokationszuordnung`
    // → …) recurses over the data, which is finite because the indirection is
    // `Box`.
    if field_carries_validation(&field.field_type) {
        s.push_str("    #[cfg_attr(feature = \"validate\", garde(dive))]\n");
    }

    // schemars: types without a built-in JsonSchema impl need an explicit override.
    // OffsetDateTime: schemars 1.x has no `time` feature — represent as ISO-8601 string
    // with the `"format": "date-time"` annotation for tooling (OpenAPI generators, etc.).
    // The same schema_with annotation is correct for BOTH the `time::OffsetDateTime`
    // variant (rfc3339 serialized) and the `String` fallback (raw ISO-8601 passthrough).
    let has_offset_datetime = matches!(
        &field.field_type,
        FieldType::Primitive(PrimitiveType::OffsetDateTime)
    ) || matches!(&field.field_type, FieldType::Array(inner) if matches!(inner.as_ref(), FieldType::Primitive(PrimitiveType::OffsetDateTime)));
    let has_date = matches!(&field.field_type, FieldType::Primitive(PrimitiveType::Date))
        || matches!(&field.field_type, FieldType::Array(inner) if matches!(inner.as_ref(), FieldType::Primitive(PrimitiveType::Date)));
    if has_offset_datetime {
        // schemars 1.x resolves optionality via the synthetic schema_with type, which does
        // not implement `_schemars_private_is_option()`.  Adding `serde(default)` alongside
        // `skip_serializing_if` lets schemars take the `has_skip_serialize_if && has_default`
        // fast path so the field is correctly omitted from the `required` array.
        s.push_str("    #[cfg_attr(feature = \"serde\", serde(default))]\n");
        s.push_str("    #[cfg_attr(feature = \"schemars\", schemars(schema_with = \"crate::schema_helpers::datetime_schema\"))]\n");

        // + serde bug-fix: without `#[serde(with = "time::serde::rfc3339")]`, the
        // `time` crate's default `Serialize` impl produces a tuple `[year,ordinal,…]`
        // instead of an ISO-8601 string — completely wrong for BO4E wire format.
        // The rfc3339 adapter is gated on BOTH `serde` and `time` features; when `time`
        // is absent the field type falls back to `String` (passthrough, no adapter needed).
        s.push_str("    #[cfg_attr(all(feature = \"serde\", feature = \"time\"), serde(with = \"time::serde::rfc3339::option\"))]\n");
    }

    if has_date {
        s.push_str("    #[cfg_attr(feature = \"serde\", serde(default))]\n");
        s.push_str("    #[cfg_attr(feature = \"schemars\", schemars(schema_with = \"crate::schema_helpers::date_schema\"))]\n");
        s.push_str("    #[cfg_attr(all(feature = \"serde\", feature = \"time\"), serde(with = \"crate::time_serde\"))]\n");
    }

    // A decimal arrives as a JSON string (BO4E-python) or a JSON number
    // (go-bo4e).  Neither serde's `String` impl nor `rust_decimal`'s own
    // `Deserialize` covers both *and* reports which spelling it saw, so both
    // builds route through `crate::decimal_serde` — whose return type flips with
    // the feature, which is why the attribute is one string here rather than two
    // cfg-split ones.  `deserialize_with`, not `with`: schemars resolves a
    // `serde(with)` path as a *type*, and this is a function.  `serialize_with`
    // because another crate in the build can make `rust_decimal` write numbers.
    if is_decimal_scalar(&field.field_type) {
        // `deserialize_with` makes a missing field an error unless `default` is
        // also given, even for an `Option`.
        s.push_str("    #[cfg_attr(feature = \"serde\", serde(default))]\n");
        s.push_str("    #[cfg_attr(feature = \"serde\", serde(serialize_with = \"crate::decimal_serde::serialize\", deserialize_with = \"crate::decimal_serde::deserialize\"))]\n");
    }

    if matches!(&field.field_type, FieldType::JsonValue) {
        s.push_str(
            "    #[cfg_attr(feature = \"json\", serde(default, deserialize_with = \"crate::json::value::deserialize_opt\"))]\n",
        );
    }

    let type_str = field_type_to_rust(&field.field_type, true);
    // `serde_json::Value` is only available when the `json` feature is active.
    // Emit a cfg-gated pair: primary type with feature, String fallback without.
    //
    // ⚠ Rust attribute scoping: attributes before a field declaration only apply
    // to that ONE field.  When two declarations share a name under mutually
    // exclusive `#[cfg]` guards, the fallback field MUST re-declare its own
    // serde/builder/schemars attributes — they are NOT inherited from the primary.
    // Omitting them causes:
    //   • None values serializing as explicit `null` instead of being skipped
    //   • camelCase rename lost → snake_case keys in JSON output (wire-format break)
    //   • schemars generating wrong schema type for the field
    if matches!(&field.field_type, FieldType::JsonValue)
        || matches!(&field.field_type, FieldType::Array(inner) if matches!(inner.as_ref(), FieldType::JsonValue))
    {
        emit_feature_gated_field(s, field, "json", &type_str, None);
    } else if has_offset_datetime {
        emit_feature_gated_field(
            s,
            field,
            "time",
            &type_str,
            Some("crate::schema_helpers::datetime_schema"),
        );
    } else if has_date {
        emit_feature_gated_field(
            s,
            field,
            "time",
            &type_str,
            Some("crate::schema_helpers::date_schema"),
        );
    } else if matches!(
        &field.field_type,
        FieldType::Primitive(PrimitiveType::Decimal)
    ) || matches!(&field.field_type, FieldType::Array(inner) if matches!(inner.as_ref(), FieldType::Primitive(PrimitiveType::Decimal)))
    {
        emit_feature_gated_field(s, field, "decimal", &type_str, None);
    } else {
        s.push_str(&format!("    pub {}: {type_str},\n", field.rust_name));
    }
}

/// Emits a cfg-gated field pair: primary type under `#[cfg(feature = "…")]` and a
/// `String`/`Option<String>` fallback under `#[cfg(not(feature = "…"))]`.
///
/// `feature` — the Cargo feature name (e.g. `"json"`, `"time"`, `"decimal"`).
/// `primary_type` — the fully resolved type string for the feature-gated variant.
///
/// Both declarations carry the **schema's** description. `schemars` lifts a
/// field's doc comment into the property description, so documenting the fallback
/// with "requires the `time` feature" instead would publish a wire contract that
/// talks about Cargo features and no longer says what the field means. What the
/// feature does to the type is documented once, in the crate-level table.
///
/// `fallback_schema_fn` — when `Some`, `emit_fallback_attrs` emits
///    `schemars(schema_with)` on the fallback field using the correct function path.
///    Pass `None` for types that need no special schemars treatment (Decimal, JsonValue).
fn emit_feature_gated_field(
    s: &mut String,
    field: &Field,
    feature: &str,
    primary_type: &str,
    fallback_schema_fn: Option<&'static str>,
) {
    // An array field falls back to `Vec<String>`, not `String`: the JSON is still
    // an array, and a scalar fallback would fail to deserialize every payload
    // that carries one.  No v202607 field has this shape; the branch is here so a
    // future schema that adds one is generated correctly rather than silently.
    let inner_fallback = match &field.field_type {
        FieldType::Array(_) => "Vec<String>",
        _ => "String",
    };
    let fallback_type = format!("Option<{inner_fallback}>");
    s.push_str(&format!("    #[cfg(feature = \"{feature}\")]\n"));
    s.push_str(&format!("    pub {}: {primary_type},\n", field.rust_name));
    // The fallback carries the *schema's* description, exactly as the primary
    // does. `schemars` lifts a field's doc comment into the property description,
    // so a fallback documented only with "requires the `time` feature" publishes
    // a wire contract that talks about Cargo features and no longer says what the
    // field means.
    if let Some(doc) = &field.description {
        for line in clean_description(doc).lines() {
            s.push_str(&format!("    /// {}\n", line));
        }
    }
    emit_fallback_attrs(s, field, fallback_schema_fn);
    s.push_str(&format!("    #[cfg(not(feature = \"{feature}\"))]\n"));
    s.push_str(&format!("    pub {}: {fallback_type},\n", field.rust_name));
}

/// Emits the serde/schemars/builder attribute stack for a cfg-fallback field.
///
/// In Rust, attributes before a field declaration apply ONLY to that field.
/// When two field declarations share the same name under mutually exclusive
/// `#[cfg]` guards (e.g. the primary `time::OffsetDateTime` field and its
/// `String` fallback), the fallback must re-declare every attribute it needs.
///
/// `fallback_schema_fn`: when `Some`, emits
/// `schemars(schema_with)` on the fallback field so JSON Schema annotations
/// (e.g. `"format": "date-time"` or `"format": "date"`) are preserved even
/// when the native time type is absent.
fn emit_fallback_attrs(s: &mut String, field: &Field, fallback_schema_fn: Option<&'static str>) {
    // serde rename: always needed so the JSON key matches the BO4E spec (camelCase).
    s.push_str(&format!(
        "    #[cfg_attr(feature = \"serde\", serde(rename = \"{}\"))]\n",
        field.name
    ));
    // Skip None values — don't emit explicit `null` keys.
    if !field.always_written {
        s.push_str(
            "    #[cfg_attr(feature = \"serde\", serde(skip_serializing_if = \"Option::is_none\"))]\n",
        );
    }
    // schemars: `schema_with` bypasses the normal is-Option? detection, so we
    // need both `skip_serializing_if` AND `serde(default)` for schemars to
    // correctly omit this field from the `required` array.
    if fallback_schema_fn.is_some() {
        s.push_str("    #[cfg_attr(feature = \"serde\", serde(default))]\n");
    }
    // Builder: same `setter(into)` semantics as primary fields — accepts `T` or `Option<T>`.
    s.push_str("    #[cfg_attr(feature = \"builder\", builder(default, setter(into)))]\n");
    // Same decimal adapter as the primary field: the fallback reads the two BO4E
    // number spellings into the lexical `String` form.  See the block in
    // `emit_field` for why one attribute serves both builds.
    if is_decimal_scalar(&field.field_type) {
        s.push_str("    #[cfg_attr(feature = \"serde\", serde(default))]\n");
        s.push_str("    #[cfg_attr(feature = \"serde\", serde(serialize_with = \"crate::decimal_serde::serialize\", deserialize_with = \"crate::decimal_serde::deserialize\"))]\n");
    }
    // Retain the JSON Schema format annotation on the fallback field so that schemars
    // produces the correct `"format"` annotation even when the native type is absent.
    if let Some(schema_fn) = fallback_schema_fn {
        s.push_str(&format!(
            "    #[cfg_attr(feature = \"schemars\", schemars(schema_with = \"{schema_fn}\"))]\n"
        ));
    }
}

fn field_type_to_rust(ft: &FieldType, optional: bool) -> String {
    let inner = match ft {
        FieldType::Identifier(name) => format!("crate::identifiers::{name}"),
        // BO references are always boxed to prevent large-struct stack bloat.
        // `Option<Box<Marktlokation>>` costs 8 bytes; `Option<Marktlokation>` can
        // cost 700+ bytes when the BO has many optional fields.
        FieldType::Bo(name) => format!("Box<{}>", name.to_upper_camel_case()),
        FieldType::Com(name) => name.to_upper_camel_case(),
        FieldType::BoEnum(name) => name.to_upper_camel_case(),
        FieldType::Primitive(p) => primitive_to_rust(p).to_owned(),
        FieldType::Array(inner) => format!("Vec<{}>", field_type_to_rust(inner, false)),
        FieldType::JsonValue => "serde_json::Value".to_owned(),
    };
    if optional {
        format!("Option<{inner}>")
    } else {
        inner
    }
}

fn primitive_to_rust(p: &PrimitiveType) -> &'static str {
    match p {
        PrimitiveType::String => "String",
        PrimitiveType::Bool => "bool",
        PrimitiveType::I64 => "i64",
        // these are the `time`-feature-active type strings; the emitter emits
        // cfg-conditional fallbacks to `String` when the features are absent.
        PrimitiveType::Decimal => "rust_decimal::Decimal",
        PrimitiveType::OffsetDateTime => "time::OffsetDateTime",
        PrimitiveType::Date => "time::Date",
    }
}

// ─── Enum emission ────────────────────────────────────────────────────────────

/// Emits one call of `bo4e_enum!`. Everything the enums share lives in that
/// macro, in `src/enums.rs`.
fn emit_enum(en: &EnumNode, names: &DiscriminantNames) -> Result<String> {
    let mut s = String::from(GENERATED);
    s.push_str("crate::enums::bo4e_enum! {\n");

    // A `_` stays in a variant name only where dropping it would merge two wire
    // values: meter size G 2.5 (`MESSPREIS_G2_5`) and G 25 (`MESSPREIS_G25`).
    if en.variants.iter().any(|w| needs_non_camel_case_allow(w)) {
        s.push_str("    #[allow(non_camel_case_types)]\n");
    }
    let description = en.description.as_deref().map(clean_description);
    let mut docs: Vec<&str> = description.iter().flat_map(|d| d.lines()).collect();
    if let Some(note) = enum_type_note(&en.name) {
        docs.push("");
        docs.extend(note.lines());
    }
    push_docs(&mut s, "    ", docs);

    // The schema's own sentence, for published JSON Schemas. The notes above are
    // for readers of the Rust docs only.
    let wire_description = description.unwrap_or_default().replace('\n', " ");
    s.push_str(&format!(
        "    pub enum {}: {:?} {{\n",
        en.name,
        wire_description.trim()
    ));

    let mut seen: HashSet<String> = HashSet::new();
    for wire in &en.variants {
        let rust = names.variant(&en.name, wire);
        if rust == "Unknown" || !seen.insert(rust.clone()) {
            anyhow::bail!(
                "enum {}: wire value {wire:?} gives the Rust variant {rust:?}, which is taken; \
                 extend `naming::screaming_to_camel` to keep them apart",
                en.name,
            );
        }
        if let Some(note) = enum_variant_note(&en.name, wire) {
            push_docs(&mut s, "        ", note.trim().lines());
        }
        s.push_str(&format!("        {rust} = {wire:?},\n"));
    }
    s.push_str("    }\n}\n");
    syn::parse_file(&s).with_context(|| format!("enum {} is not valid Rust", en.name))?;
    Ok(s)
}

/// First line of every generated file.
const GENERATED: &str = "// @generated — do not edit by hand\n\n";

fn push_docs<'a>(s: &mut String, indent: &str, lines: impl IntoIterator<Item = &'a str>) {
    for line in lines {
        s.push_str(format!("{indent}/// {line}").trim_end());
        s.push('\n');
    }
}

/// The cross-field rules of a struct: functions in `crate::validation::<series>`,
/// each with the feature that gives the fields it reads a comparable type.
fn cross_field_validators(name: &str) -> &'static [(&'static str, Option<&'static str>)] {
    const TIME: Option<&str> = Some("time");
    const DECIMAL: Option<&str> = Some("decimal");
    match name {
        "Marktlokation" => &[("validate_marktlokation", None)],
        "Messlokation" => &[("validate_messlokation", None)],
        "Zeitraum" => &[("validate_zeitraum", None)],
        "Vertrag" => &[("validate_vertrag_dates", TIME)],
        "Buendelvertrag" => &[("validate_buendelvertrag_dates", TIME)],
        "Vertragsteil" => &[
            ("validate_vertragsteil_dates", TIME),
            ("validate_vertragsteil_mengen", DECIMAL),
        ],
        "Angebotsvariante" => &[
            ("validate_angebotsvariante_kosten", DECIMAL),
            ("validate_angebotsvariante_menge", DECIMAL),
        ],
        "Preisstaffel" => &[("validate_preisstaffel_grenzen", DECIMAL)],
        "RelativePreisposition" => &[("validate_relative_preisposition_referenz", None)],
        "Rechnung" => &[
            ("validate_rechnung_storno", None),
            ("validate_rechnung_brutto", DECIMAL),
            ("validate_rechnung_steuer", DECIMAL),
        ],
        "Rechnungsposition" => &[("validate_rechnungsposition_gesamtpreis", DECIMAL)],
        "Angebotsposition" => &[("validate_angebotsposition_kosten", DECIMAL)],
        "Kostenposition" => &[
            ("validate_kostenposition_dates", TIME),
            ("validate_kostenposition_betrag", DECIMAL),
        ],
        "Fremdkostenposition" => &[
            ("validate_fremdkostenposition_dates", TIME),
            ("validate_fremdkostenposition_betrag", DECIMAL),
        ],
        "Kostenblock" => &[("validate_kostenblock_summe", DECIMAL)],
        "Fremdkostenblock" => &[("validate_fremdkostenblock_summe", DECIMAL)],
        "Fremdkosten" => &[("validate_fremdkosten_summe", DECIMAL)],
        "Tarifpreiszeitscheibe" => &[("validate_tarifpreiszeitscheibe_ids", None)],
        _ => &[],
    }
}

// ─── Curated interop / provenance notes ──────────────────────────────────────

/// Returns extra type-level rustdoc for an enum whose real-world use carries a
/// caveat the terse BO4E schema `description` does not capture: codelist
/// provenance, an upstream gap, or a forward-compat wire string.
///
/// Keyed by the UpperCamelCase Rust enum name.  Blank lines are preserved so the
/// note renders as proper Markdown paragraphs in rustdoc.
fn enum_type_note(name: &str) -> Option<&'static str> {
    match name {
        // State the provenance so downstream can decide whether to keep a
        // parse-coverage guard.  BO4E does not tag its enums with a BDEW Codeliste
        // release, so we document the schema tag that is the actual source of truth.
        "BdewArtikelnummer" => Some(
            "# Provenance\n\
             \n\
             The variants are transcribed 1:1 from the `BdewArtikelnummer` enum of the\n\
             pinned BO4E schema release (see the module's schema-version tag, e.g.\n\
             `v202607.0.0`).  BO4E does not annotate this enum with the corresponding\n\
             *BDEW Codeliste der Artikelnummern und Artikel-IDs* release, so treat the\n\
             BO4E schema tag — not a BDEW Codeliste version — as the authoritative\n\
             coverage signal.  New codes arrive only via a schema bump; the per-release\n\
             CHANGELOG records enum additions.  Values absent from this version decode\n\
             to [`BdewArtikelnummer::Unknown`]; use `from_wire` to reject them strictly.",
        ),
        // Gasqualitaet has no H2-blend variant in the current schema.
        "Gasqualitaet" => Some(
            "# Forward compatibility (H2 blends)\n\
             \n\
             As of the current schema this enum models only `H_GAS` / `L_GAS`.  Hydrogen\n\
             blend qualities expected from the 2026–2028 DVGW G 260 / BNetzA wave are not\n\
             yet standardized in BO4E; until they are, such wire values decode to\n\
             [`Gasqualitaet::Unknown`].  Do **not** hard-code a speculative wire string —\n\
             when BO4E adds the variant it will appear here (and in the CHANGELOG) with\n\
             its canonical spelling, and lenient decoding will start resolving it.",
        ),
        // Rechnungstyp has no correction/reversal value.
        "Rechnungstyp" => Some(
            "# Correction / reversal invoices\n\
             \n\
             BO4E does not model a Korrektur/Storno value in this enum.  The sanctioned\n\
             representation is a process label carried as a `ZusatzAttribut` on the\n\
             `Rechnung` (e.g. `rechnungsart = \"KORREKTURRECHNUNG\"`) rather than a\n\
             dedicated `Rechnungstyp` variant.  This is an upstream BO4E modelling gap;\n\
             if a future schema introduces a correction value it will surface here.",
        ),
        _ => None,
    }
}

/// Returns extra rustdoc for a specific `(enum, wire_value)` variant, rendered
/// directly above the variant so it is visible at the point of selection.
///
/// Keyed by the UpperCamelCase enum name and the raw JSON wire value.
fn enum_variant_note(enum_name: &str, wire_value: &str) -> Option<&'static str> {
    match (enum_name, wire_value) {
        // The same real-world "intelligentes Messsystem" concept is spelled with
        // three `s` here but two `s` in `Geraetetyp` — faithful to BO4E v202607
        // upstream, which is internally inconsistent.  Flag both sides so a payload
        // is never built with the wrong spelling for the wrong BO.
        ("Zaehlertyp", "INTELLIGENTES_MESSSYSTEM") => Some(
            "\n**Wire spelling:** `INTELLIGENTES_MESSSYSTEM` (three `s`).  ⚠ BO4E spells the\n\
             *same* iMSys concept differently across BOs: `Geraetetyp::IntelligentesMessystem`\n\
             uses `INTELLIGENTES_MESSYSTEM` (two `s`).  This divergence is upstream, not a\n\
             `rubo4e` transcription error; each BO keeps its own canonical spelling.",
        ),
        ("Geraetetyp", "INTELLIGENTES_MESSYSTEM") => Some(
            "\n**Wire spelling:** `INTELLIGENTES_MESSYSTEM` (two `s`).  ⚠ BO4E spells the\n\
             *same* iMSys concept differently across BOs: `Zaehlertyp::IntelligentesMesssystem`\n\
             uses `INTELLIGENTES_MESSSYSTEM` (three `s`).  This divergence is upstream, not a\n\
             `rubo4e` transcription error; each BO keeps its own canonical spelling.",
        ),
        _ => None,
    }
}

// ─── RST → Markdown doc cleanup ──────────────────────────────────────────────

/// Strips RST directives from a BO4E JSON Schema description and converts the
/// remaining content to Markdown suitable for rustdoc.
///
/// Transformations applied:
/// - `.. raw:: html` blocks (and their indented content) are removed entirely.
/// - `.. image::` directives are removed.
/// - `.. HINT::` converts the following RST hyperlink to `> **Note:** [text](url)`.
/// - Standalone RST hyperlinks `` `text <url>`_ `` are converted to `[text](url)`.
/// - Trailing blank lines are trimmed.
fn clean_description(desc: &str) -> String {
    let mut output: Vec<String> = Vec::new();
    let mut skip_directive = false;
    let mut hint_next = false;

    for line in desc.lines() {
        let trimmed = line.trim();

        // Directive block start: skip until a non-indented/non-empty line.
        if trimmed.starts_with(".. raw::") || trimmed.starts_with(".. image::") {
            skip_directive = true;
            continue;
        }

        // HINT directive: next non-empty, indented line is the RST link to convert.
        if trimmed == ".. HINT::" {
            hint_next = true;
            skip_directive = true;
            continue;
        }

        // While inside a directive block, skip indented / blank lines.
        if skip_directive {
            if trimmed.is_empty() {
                continue;
            }
            // Non-empty, non-indented: the block ends here.
            if !line.starts_with(' ') && !line.starts_with('\t') {
                skip_directive = false;
            } else {
                // Indented content of a directive.
                if hint_next && trimmed.starts_with('`') && trimmed.ends_with("`_") {
                    // Convert RST hyperlink to Markdown note.
                    if let Some(md) = rst_link_to_markdown(trimmed) {
                        output.push(format!("> **Note:** {md}"));
                    }
                    hint_next = false;
                }
                continue;
            }
        }

        hint_next = false;
        // Convert any inline RST hyperlinks on regular lines.
        let converted = convert_rst_links(trimmed);
        // Wrap bare URLs (not already inside `<...>` or `(...)`) so rustdoc creates hyperlinks.
        let converted = wrap_bare_urls(&converted);
        output.push(converted);
    }

    // Post-process: indent list-item continuation lines so rustdoc can parse the
    // list correctly and clippy::doc_lazy_continuation /
    // doc_list_item_without_indentation don't fire.
    //
    // Rules (Markdown / rustdoc):
    //   Bullet list  (`* ` / `- `)  → continuation indented 2 spaces
    //   Numbered list (`N. `)        → continuation indented 3 spaces (len of "1. ")
    //
    // A line is a "continuation" when it is non-empty, not blank, not a new list
    // item, and immediately follows a list-item line.
    let mut result: Vec<String> = Vec::with_capacity(output.len());
    // None = not in list; Some(n) = in list, continuation indent = n spaces
    let mut list_indent: Option<usize> = None;
    for line in &output {
        let is_blank = line.trim().is_empty();

        // Detect bullet list item: starts with `* ` or `- `
        let is_bullet = line.starts_with("* ") || line.starts_with("- ");
        // Detect numbered list item: one or more digits followed by `. `
        let is_numbered = {
            let dot_pos = line.find(". ");
            dot_pos.is_some_and(|i| i > 0 && line[..i].chars().all(|c| c.is_ascii_digit()))
        };
        // Already-indented line (from the schema source or a prior pass)
        let already_indented = line.starts_with("  ");

        if is_bullet {
            list_indent = Some(2);
            result.push(line.clone());
        } else if is_numbered {
            list_indent = Some(3);
            result.push(line.clone());
        } else if is_blank {
            list_indent = None;
            result.push(line.clone());
        } else if let Some(indent) = list_indent {
            if already_indented {
                // Already indented enough — keep as-is but stay in list context.
                result.push(line.clone());
            } else {
                // Continuation line — prepend the required indent.
                result.push(format!("{}{line}", " ".repeat(indent)));
            }
        } else {
            result.push(line.clone());
        }
    }

    // Trim trailing blank lines.
    while result.last().is_some_and(|l: &String| l.trim().is_empty()) {
        result.pop();
    }

    result.join("\n")
}

/// Wraps bare `http://` / `https://` URLs that are not already inside `<...>`,
/// `(...)`, or `[...](...)` Markdown link syntax so that rustdoc renders them
/// as clickable hyperlinks.  Only wraps URLs that are immediately preceded by a
/// space, `(`, or start-of-string and followed by a space, `)`, or end-of-string.
fn wrap_bare_urls(line: &str) -> String {
    // Fast path: no URL scheme present.
    if !line.contains("http://") && !line.contains("https://") {
        return line.to_owned();
    }
    let mut result = String::with_capacity(line.len() + 8);
    let mut chars = line.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        // Check if we're at the start of a URL.
        let rest = &line[i..];
        if rest.starts_with("http://") || rest.starts_with("https://") {
            // Look at what precedes: must be a boundary character (space, (, or start).
            let preceded_by_boundary = i == 0 || {
                let prev: char = line[..i].chars().next_back().unwrap();
                prev == ' ' || prev == '(' || prev == '\t'
            };
            if preceded_by_boundary {
                // Find the end of the URL: stop at whitespace or closing ) / >
                let url_end = rest
                    .find(|c: char| c.is_whitespace() || c == ')' || c == '>')
                    .unwrap_or(rest.len());
                let url = &rest[..url_end];
                // Avoid double-wrapping (already in <...>) or Markdown link targets.
                let already_wrapped = i > 0 && line[..i].ends_with('<');
                let in_md_link = i > 0 && line[..i].ends_with('(');
                if already_wrapped || in_md_link {
                    result.push(c);
                } else {
                    result.push('<');
                    result.push_str(url);
                    result.push('>');
                    // Advance past the URL characters we've already emitted.
                    for _ in 1..url.len() {
                        chars.next();
                    }
                }
                continue;
            }
        }
        result.push(c);
    }
    result
}

/// Converts a RST hyperlink `` `text <url>`_ `` to a Markdown link `[text](url)`.
/// Returns `None` if the pattern is not recognised.
fn rst_link_to_markdown(rst: &str) -> Option<String> {
    // Pattern: `text <url>`_
    let inner = rst.strip_prefix('`')?.strip_suffix("`_")?;
    let angle_open = inner.rfind(" <")?;
    let angle_close = inner.rfind('>')?;
    if angle_close <= angle_open {
        return None;
    }
    let text = inner[..angle_open].trim();
    let url = inner[angle_open + 2..angle_close].trim();
    Some(format!("[{text}]({url})"))
}

/// Converts all inline RST hyperlinks on a single line to Markdown links.
fn convert_rst_links(line: &str) -> String {
    // Simple scan: find `` `...`_ `` patterns and replace them.
    let mut result = String::with_capacity(line.len());
    let mut remaining = line;
    while let Some(start) = remaining.find('`') {
        result.push_str(&remaining[..start]);
        remaining = &remaining[start..];
        // Find matching closing `_
        if let Some(end) = remaining[1..].find("`_") {
            let rst_span = &remaining[..end + 3]; // includes closing `_
            if let Some(md) = rst_link_to_markdown(rst_span) {
                result.push_str(&md);
            } else {
                result.push_str(rst_span);
            }
            remaining = &remaining[end + 3..];
        } else {
            // No matching close — emit as-is.
            result.push_str(remaining);
            remaining = "";
        }
    }
    result.push_str(remaining);
    result
}

// ─── Formatting ───────────────────────────────────────────────────────────────

/// Parses the generated Rust source with `syn` and formats it with `prettyplease`.
pub fn format_source(raw: String) -> Result<String> {
    let file = syn::parse_file(&raw)
        .map_err(|e| anyhow::anyhow!("syn parse error: {e}\n--- source ---\n{raw}"))?;
    // `syn` drops comments, so the marker goes on last.
    Ok(format!("{GENERATED}{}", prettyplease::unparse(&file)))
}
