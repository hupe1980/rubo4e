#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
#[non_exhaustive]
pub enum Landescode {
    #[cfg_attr(feature = "serde", serde(rename = "AF"))]
    Af,
    #[cfg_attr(feature = "serde", serde(rename = "AX"))]
    Ax,
    #[cfg_attr(feature = "serde", serde(rename = "AL"))]
    Al,
    #[cfg_attr(feature = "serde", serde(rename = "DZ"))]
    Dz,
    #[cfg_attr(feature = "serde", serde(rename = "AS"))]
    As,
    #[cfg_attr(feature = "serde", serde(rename = "AD"))]
    Ad,
    #[cfg_attr(feature = "serde", serde(rename = "AO"))]
    Ao,
    #[cfg_attr(feature = "serde", serde(rename = "AI"))]
    Ai,
    #[cfg_attr(feature = "serde", serde(rename = "AQ"))]
    Aq,
    #[cfg_attr(feature = "serde", serde(rename = "AG"))]
    Ag,
    #[cfg_attr(feature = "serde", serde(rename = "AR"))]
    Ar,
    #[cfg_attr(feature = "serde", serde(rename = "AM"))]
    Am,
    #[cfg_attr(feature = "serde", serde(rename = "AW"))]
    Aw,
    #[cfg_attr(feature = "serde", serde(rename = "AU"))]
    Au,
    #[cfg_attr(feature = "serde", serde(rename = "AT"))]
    At,
    #[cfg_attr(feature = "serde", serde(rename = "AZ"))]
    Az,
    #[cfg_attr(feature = "serde", serde(rename = "BS"))]
    Bs,
    #[cfg_attr(feature = "serde", serde(rename = "BH"))]
    Bh,
    #[cfg_attr(feature = "serde", serde(rename = "BD"))]
    Bd,
    #[cfg_attr(feature = "serde", serde(rename = "BB"))]
    Bb,
    #[cfg_attr(feature = "serde", serde(rename = "BY"))]
    By,
    #[cfg_attr(feature = "serde", serde(rename = "BE"))]
    Be,
    #[cfg_attr(feature = "serde", serde(rename = "BZ"))]
    Bz,
    #[cfg_attr(feature = "serde", serde(rename = "BJ"))]
    Bj,
    #[cfg_attr(feature = "serde", serde(rename = "BM"))]
    Bm,
    #[cfg_attr(feature = "serde", serde(rename = "BT"))]
    Bt,
    #[cfg_attr(feature = "serde", serde(rename = "BO"))]
    Bo,
    #[cfg_attr(feature = "serde", serde(rename = "BQ"))]
    Bq,
    #[cfg_attr(feature = "serde", serde(rename = "BA"))]
    Ba,
    #[cfg_attr(feature = "serde", serde(rename = "BW"))]
    Bw,
    #[cfg_attr(feature = "serde", serde(rename = "BV"))]
    Bv,
    #[cfg_attr(feature = "serde", serde(rename = "BR"))]
    Br,
    #[cfg_attr(feature = "serde", serde(rename = "IO"))]
    Io,
    #[cfg_attr(feature = "serde", serde(rename = "BN"))]
    Bn,
    #[cfg_attr(feature = "serde", serde(rename = "BG"))]
    Bg,
    #[cfg_attr(feature = "serde", serde(rename = "BF"))]
    Bf,
    #[cfg_attr(feature = "serde", serde(rename = "BI"))]
    Bi,
    #[cfg_attr(feature = "serde", serde(rename = "KH"))]
    Kh,
    #[cfg_attr(feature = "serde", serde(rename = "CM"))]
    Cm,
    #[cfg_attr(feature = "serde", serde(rename = "CA"))]
    Ca,
    #[cfg_attr(feature = "serde", serde(rename = "CV"))]
    Cv,
    #[cfg_attr(feature = "serde", serde(rename = "KY"))]
    Ky,
    #[cfg_attr(feature = "serde", serde(rename = "CF"))]
    Cf,
    #[cfg_attr(feature = "serde", serde(rename = "TD"))]
    Td,
    #[cfg_attr(feature = "serde", serde(rename = "CL"))]
    Cl,
    #[cfg_attr(feature = "serde", serde(rename = "CN"))]
    Cn,
    #[cfg_attr(feature = "serde", serde(rename = "CX"))]
    Cx,
    #[cfg_attr(feature = "serde", serde(rename = "CC"))]
    Cc,
    #[cfg_attr(feature = "serde", serde(rename = "CO"))]
    Co,
    #[cfg_attr(feature = "serde", serde(rename = "KM"))]
    Km,
    #[cfg_attr(feature = "serde", serde(rename = "CG"))]
    Cg,
    #[cfg_attr(feature = "serde", serde(rename = "CD"))]
    Cd,
    #[cfg_attr(feature = "serde", serde(rename = "CK"))]
    Ck,
    #[cfg_attr(feature = "serde", serde(rename = "CR"))]
    Cr,
    #[cfg_attr(feature = "serde", serde(rename = "CI"))]
    Ci,
    #[cfg_attr(feature = "serde", serde(rename = "HR"))]
    Hr,
    #[cfg_attr(feature = "serde", serde(rename = "CU"))]
    Cu,
    #[cfg_attr(feature = "serde", serde(rename = "CW"))]
    Cw,
    #[cfg_attr(feature = "serde", serde(rename = "CY"))]
    Cy,
    #[cfg_attr(feature = "serde", serde(rename = "CZ"))]
    Cz,
    #[cfg_attr(feature = "serde", serde(rename = "DK"))]
    Dk,
    #[cfg_attr(feature = "serde", serde(rename = "DJ"))]
    Dj,
    #[cfg_attr(feature = "serde", serde(rename = "DM"))]
    Dm,
    #[cfg_attr(feature = "serde", serde(rename = "DO"))]
    Do,
    #[cfg_attr(feature = "serde", serde(rename = "EC"))]
    Ec,
    #[cfg_attr(feature = "serde", serde(rename = "EG"))]
    Eg,
    #[cfg_attr(feature = "serde", serde(rename = "SV"))]
    Sv,
    #[cfg_attr(feature = "serde", serde(rename = "GQ"))]
    Gq,
    #[cfg_attr(feature = "serde", serde(rename = "ER"))]
    Er,
    #[cfg_attr(feature = "serde", serde(rename = "EE"))]
    Ee,
    #[cfg_attr(feature = "serde", serde(rename = "ET"))]
    Et,
    #[cfg_attr(feature = "serde", serde(rename = "FK"))]
    Fk,
    #[cfg_attr(feature = "serde", serde(rename = "FO"))]
    Fo,
    #[cfg_attr(feature = "serde", serde(rename = "FJ"))]
    Fj,
    #[cfg_attr(feature = "serde", serde(rename = "FI"))]
    Fi,
    #[cfg_attr(feature = "serde", serde(rename = "FR"))]
    Fr,
    #[cfg_attr(feature = "serde", serde(rename = "GF"))]
    Gf,
    #[cfg_attr(feature = "serde", serde(rename = "PF"))]
    Pf,
    #[cfg_attr(feature = "serde", serde(rename = "TF"))]
    Tf,
    #[cfg_attr(feature = "serde", serde(rename = "GA"))]
    Ga,
    #[cfg_attr(feature = "serde", serde(rename = "GM"))]
    Gm,
    #[cfg_attr(feature = "serde", serde(rename = "GE"))]
    Ge,
    #[cfg_attr(feature = "serde", serde(rename = "DE"))]
    De,
    #[cfg_attr(feature = "serde", serde(rename = "GH"))]
    Gh,
    #[cfg_attr(feature = "serde", serde(rename = "GI"))]
    Gi,
    #[cfg_attr(feature = "serde", serde(rename = "GR"))]
    Gr,
    #[cfg_attr(feature = "serde", serde(rename = "GL"))]
    Gl,
    #[cfg_attr(feature = "serde", serde(rename = "GD"))]
    Gd,
    #[cfg_attr(feature = "serde", serde(rename = "GP"))]
    Gp,
    #[cfg_attr(feature = "serde", serde(rename = "GU"))]
    Gu,
    #[cfg_attr(feature = "serde", serde(rename = "GT"))]
    Gt,
    #[cfg_attr(feature = "serde", serde(rename = "GG"))]
    Gg,
    #[cfg_attr(feature = "serde", serde(rename = "GN"))]
    Gn,
    #[cfg_attr(feature = "serde", serde(rename = "GW"))]
    Gw,
    #[cfg_attr(feature = "serde", serde(rename = "GY"))]
    Gy,
    #[cfg_attr(feature = "serde", serde(rename = "HT"))]
    Ht,
    #[cfg_attr(feature = "serde", serde(rename = "HM"))]
    Hm,
    #[cfg_attr(feature = "serde", serde(rename = "VA"))]
    Va,
    #[cfg_attr(feature = "serde", serde(rename = "HN"))]
    Hn,
    #[cfg_attr(feature = "serde", serde(rename = "HK"))]
    Hk,
    #[cfg_attr(feature = "serde", serde(rename = "HU"))]
    Hu,
    #[cfg_attr(feature = "serde", serde(rename = "IS"))]
    Is,
    #[cfg_attr(feature = "serde", serde(rename = "IN"))]
    In,
    #[cfg_attr(feature = "serde", serde(rename = "ID"))]
    Id,
    #[cfg_attr(feature = "serde", serde(rename = "IR"))]
    Ir,
    #[cfg_attr(feature = "serde", serde(rename = "IQ"))]
    Iq,
    #[cfg_attr(feature = "serde", serde(rename = "IE"))]
    Ie,
    #[cfg_attr(feature = "serde", serde(rename = "IM"))]
    Im,
    #[cfg_attr(feature = "serde", serde(rename = "IL"))]
    Il,
    #[cfg_attr(feature = "serde", serde(rename = "IT"))]
    It,
    #[cfg_attr(feature = "serde", serde(rename = "JM"))]
    Jm,
    #[cfg_attr(feature = "serde", serde(rename = "JP"))]
    Jp,
    #[cfg_attr(feature = "serde", serde(rename = "JE"))]
    Je,
    #[cfg_attr(feature = "serde", serde(rename = "JO"))]
    Jo,
    #[cfg_attr(feature = "serde", serde(rename = "KZ"))]
    Kz,
    #[cfg_attr(feature = "serde", serde(rename = "KE"))]
    Ke,
    #[cfg_attr(feature = "serde", serde(rename = "KI"))]
    Ki,
    #[cfg_attr(feature = "serde", serde(rename = "KP"))]
    Kp,
    #[cfg_attr(feature = "serde", serde(rename = "KR"))]
    Kr,
    #[cfg_attr(feature = "serde", serde(rename = "XK"))]
    Xk,
    #[cfg_attr(feature = "serde", serde(rename = "KW"))]
    Kw,
    #[cfg_attr(feature = "serde", serde(rename = "KG"))]
    Kg,
    #[cfg_attr(feature = "serde", serde(rename = "LA"))]
    La,
    #[cfg_attr(feature = "serde", serde(rename = "LV"))]
    Lv,
    #[cfg_attr(feature = "serde", serde(rename = "LB"))]
    Lb,
    #[cfg_attr(feature = "serde", serde(rename = "LS"))]
    Ls,
    #[cfg_attr(feature = "serde", serde(rename = "LR"))]
    Lr,
    #[cfg_attr(feature = "serde", serde(rename = "LY"))]
    Ly,
    #[cfg_attr(feature = "serde", serde(rename = "LI"))]
    Li,
    #[cfg_attr(feature = "serde", serde(rename = "LT"))]
    Lt,
    #[cfg_attr(feature = "serde", serde(rename = "LU"))]
    Lu,
    #[cfg_attr(feature = "serde", serde(rename = "MO"))]
    Mo,
    #[cfg_attr(feature = "serde", serde(rename = "MK"))]
    Mk,
    #[cfg_attr(feature = "serde", serde(rename = "MG"))]
    Mg,
    #[cfg_attr(feature = "serde", serde(rename = "MW"))]
    Mw,
    #[cfg_attr(feature = "serde", serde(rename = "MY"))]
    My,
    #[cfg_attr(feature = "serde", serde(rename = "MV"))]
    Mv,
    #[cfg_attr(feature = "serde", serde(rename = "ML"))]
    Ml,
    #[cfg_attr(feature = "serde", serde(rename = "MT"))]
    Mt,
    #[cfg_attr(feature = "serde", serde(rename = "MH"))]
    Mh,
    #[cfg_attr(feature = "serde", serde(rename = "MQ"))]
    Mq,
    #[cfg_attr(feature = "serde", serde(rename = "MR"))]
    Mr,
    #[cfg_attr(feature = "serde", serde(rename = "MU"))]
    Mu,
    #[cfg_attr(feature = "serde", serde(rename = "YT"))]
    Yt,
    #[cfg_attr(feature = "serde", serde(rename = "MX"))]
    Mx,
    #[cfg_attr(feature = "serde", serde(rename = "FM"))]
    Fm,
    #[cfg_attr(feature = "serde", serde(rename = "MD"))]
    Md,
    #[cfg_attr(feature = "serde", serde(rename = "MC"))]
    Mc,
    #[cfg_attr(feature = "serde", serde(rename = "MN"))]
    Mn,
    #[cfg_attr(feature = "serde", serde(rename = "ME"))]
    Me,
    #[cfg_attr(feature = "serde", serde(rename = "MS"))]
    Ms,
    #[cfg_attr(feature = "serde", serde(rename = "MA"))]
    Ma,
    #[cfg_attr(feature = "serde", serde(rename = "MZ"))]
    Mz,
    #[cfg_attr(feature = "serde", serde(rename = "MM"))]
    Mm,
    #[cfg_attr(feature = "serde", serde(rename = "NA"))]
    Na,
    #[cfg_attr(feature = "serde", serde(rename = "NR"))]
    Nr,
    #[cfg_attr(feature = "serde", serde(rename = "NP"))]
    Np,
    #[cfg_attr(feature = "serde", serde(rename = "NL"))]
    Nl,
    #[cfg_attr(feature = "serde", serde(rename = "NC"))]
    Nc,
    #[cfg_attr(feature = "serde", serde(rename = "NZ"))]
    Nz,
    #[cfg_attr(feature = "serde", serde(rename = "NI"))]
    Ni,
    #[cfg_attr(feature = "serde", serde(rename = "NE"))]
    Ne,
    #[cfg_attr(feature = "serde", serde(rename = "NG"))]
    Ng,
    #[cfg_attr(feature = "serde", serde(rename = "NU"))]
    Nu,
    #[cfg_attr(feature = "serde", serde(rename = "NF"))]
    Nf,
    #[cfg_attr(feature = "serde", serde(rename = "MP"))]
    Mp,
    #[cfg_attr(feature = "serde", serde(rename = "NO"))]
    No,
    #[cfg_attr(feature = "serde", serde(rename = "OM"))]
    Om,
    #[cfg_attr(feature = "serde", serde(rename = "PK"))]
    Pk,
    #[cfg_attr(feature = "serde", serde(rename = "PW"))]
    Pw,
    #[cfg_attr(feature = "serde", serde(rename = "PS"))]
    Ps,
    #[cfg_attr(feature = "serde", serde(rename = "PA"))]
    Pa,
    #[cfg_attr(feature = "serde", serde(rename = "PG"))]
    Pg,
    #[cfg_attr(feature = "serde", serde(rename = "PY"))]
    Py,
    #[cfg_attr(feature = "serde", serde(rename = "PE"))]
    Pe,
    #[cfg_attr(feature = "serde", serde(rename = "PH"))]
    Ph,
    #[cfg_attr(feature = "serde", serde(rename = "PN"))]
    Pn,
    #[cfg_attr(feature = "serde", serde(rename = "PL"))]
    Pl,
    #[cfg_attr(feature = "serde", serde(rename = "PT"))]
    Pt,
    #[cfg_attr(feature = "serde", serde(rename = "PR"))]
    Pr,
    #[cfg_attr(feature = "serde", serde(rename = "QA"))]
    Qa,
    #[cfg_attr(feature = "serde", serde(rename = "RE"))]
    Re,
    #[cfg_attr(feature = "serde", serde(rename = "RO"))]
    Ro,
    #[cfg_attr(feature = "serde", serde(rename = "RU"))]
    Ru,
    #[cfg_attr(feature = "serde", serde(rename = "RW"))]
    Rw,
    #[cfg_attr(feature = "serde", serde(rename = "BL"))]
    Bl,
    #[cfg_attr(feature = "serde", serde(rename = "SH"))]
    Sh,
    #[cfg_attr(feature = "serde", serde(rename = "KN"))]
    Kn,
    #[cfg_attr(feature = "serde", serde(rename = "LC"))]
    Lc,
    #[cfg_attr(feature = "serde", serde(rename = "MF"))]
    Mf,
    #[cfg_attr(feature = "serde", serde(rename = "PM"))]
    Pm,
    #[cfg_attr(feature = "serde", serde(rename = "VC"))]
    Vc,
    #[cfg_attr(feature = "serde", serde(rename = "WS"))]
    Ws,
    #[cfg_attr(feature = "serde", serde(rename = "SM"))]
    Sm,
    #[cfg_attr(feature = "serde", serde(rename = "ST"))]
    St,
    #[cfg_attr(feature = "serde", serde(rename = "SA"))]
    Sa,
    #[cfg_attr(feature = "serde", serde(rename = "SN"))]
    Sn,
    #[cfg_attr(feature = "serde", serde(rename = "RS"))]
    Rs,
    #[cfg_attr(feature = "serde", serde(rename = "SC"))]
    Sc,
    #[cfg_attr(feature = "serde", serde(rename = "SL"))]
    Sl,
    #[cfg_attr(feature = "serde", serde(rename = "SG"))]
    Sg,
    #[cfg_attr(feature = "serde", serde(rename = "SX"))]
    Sx,
    #[cfg_attr(feature = "serde", serde(rename = "SK"))]
    Sk,
    #[cfg_attr(feature = "serde", serde(rename = "SI"))]
    Si,
    #[cfg_attr(feature = "serde", serde(rename = "SB"))]
    Sb,
    #[cfg_attr(feature = "serde", serde(rename = "SO"))]
    So,
    #[cfg_attr(feature = "serde", serde(rename = "ZA"))]
    Za,
    #[cfg_attr(feature = "serde", serde(rename = "GS"))]
    Gs,
    #[cfg_attr(feature = "serde", serde(rename = "SS"))]
    Ss,
    #[cfg_attr(feature = "serde", serde(rename = "ES"))]
    Es,
    #[cfg_attr(feature = "serde", serde(rename = "LK"))]
    Lk,
    #[cfg_attr(feature = "serde", serde(rename = "SD"))]
    Sd,
    #[cfg_attr(feature = "serde", serde(rename = "SR"))]
    Sr,
    #[cfg_attr(feature = "serde", serde(rename = "SJ"))]
    Sj,
    #[cfg_attr(feature = "serde", serde(rename = "SZ"))]
    Sz,
    #[cfg_attr(feature = "serde", serde(rename = "SE"))]
    Se,
    #[cfg_attr(feature = "serde", serde(rename = "CH"))]
    Ch,
    #[cfg_attr(feature = "serde", serde(rename = "SY"))]
    Sy,
    #[cfg_attr(feature = "serde", serde(rename = "TW"))]
    Tw,
    #[cfg_attr(feature = "serde", serde(rename = "TJ"))]
    Tj,
    #[cfg_attr(feature = "serde", serde(rename = "TZ"))]
    Tz,
    #[cfg_attr(feature = "serde", serde(rename = "TH"))]
    Th,
    #[cfg_attr(feature = "serde", serde(rename = "TL"))]
    Tl,
    #[cfg_attr(feature = "serde", serde(rename = "TG"))]
    Tg,
    #[cfg_attr(feature = "serde", serde(rename = "TK"))]
    Tk,
    #[cfg_attr(feature = "serde", serde(rename = "TO"))]
    To,
    #[cfg_attr(feature = "serde", serde(rename = "TT"))]
    Tt,
    #[cfg_attr(feature = "serde", serde(rename = "TN"))]
    Tn,
    #[cfg_attr(feature = "serde", serde(rename = "TR"))]
    Tr,
    #[cfg_attr(feature = "serde", serde(rename = "TM"))]
    Tm,
    #[cfg_attr(feature = "serde", serde(rename = "TC"))]
    Tc,
    #[cfg_attr(feature = "serde", serde(rename = "TV"))]
    Tv,
    #[cfg_attr(feature = "serde", serde(rename = "UG"))]
    Ug,
    #[cfg_attr(feature = "serde", serde(rename = "UA"))]
    Ua,
    #[cfg_attr(feature = "serde", serde(rename = "AE"))]
    Ae,
    #[cfg_attr(feature = "serde", serde(rename = "GB"))]
    Gb,
    #[cfg_attr(feature = "serde", serde(rename = "US"))]
    Us,
    #[cfg_attr(feature = "serde", serde(rename = "UM"))]
    Um,
    #[cfg_attr(feature = "serde", serde(rename = "UY"))]
    Uy,
    #[cfg_attr(feature = "serde", serde(rename = "UZ"))]
    Uz,
    #[cfg_attr(feature = "serde", serde(rename = "VU"))]
    Vu,
    #[cfg_attr(feature = "serde", serde(rename = "VE"))]
    Ve,
    #[cfg_attr(feature = "serde", serde(rename = "VN"))]
    Vn,
    #[cfg_attr(feature = "serde", serde(rename = "VG"))]
    Vg,
    #[cfg_attr(feature = "serde", serde(rename = "VI"))]
    Vi,
    #[cfg_attr(feature = "serde", serde(rename = "WF"))]
    Wf,
    #[cfg_attr(feature = "serde", serde(rename = "EH"))]
    Eh,
    #[cfg_attr(feature = "serde", serde(rename = "YE"))]
    Ye,
    #[cfg_attr(feature = "serde", serde(rename = "ZM"))]
    Zm,
    #[cfg_attr(feature = "serde", serde(rename = "ZW"))]
    Zw,
    /// Unknown or future variant — produced when deserializing a value
    /// that is not yet known to this version of the library.
    #[cfg_attr(feature = "serde", serde(other, rename = "UNKNOWN"))]
    Unknown,
}
impl Landescode {
    /// All variants defined by the BO4E schema, in declaration order.
    ///
    /// Excludes the forward-compatibility [`Landescode::Unknown`] catch-all, so this
    /// is exactly the set of values that appear on the wire. Use it to drift-guard
    /// SQL `CHECK` lists and mappings.
    pub const VARIANTS: &'static [Self] = &[
        Self::Af,
        Self::Ax,
        Self::Al,
        Self::Dz,
        Self::As,
        Self::Ad,
        Self::Ao,
        Self::Ai,
        Self::Aq,
        Self::Ag,
        Self::Ar,
        Self::Am,
        Self::Aw,
        Self::Au,
        Self::At,
        Self::Az,
        Self::Bs,
        Self::Bh,
        Self::Bd,
        Self::Bb,
        Self::By,
        Self::Be,
        Self::Bz,
        Self::Bj,
        Self::Bm,
        Self::Bt,
        Self::Bo,
        Self::Bq,
        Self::Ba,
        Self::Bw,
        Self::Bv,
        Self::Br,
        Self::Io,
        Self::Bn,
        Self::Bg,
        Self::Bf,
        Self::Bi,
        Self::Kh,
        Self::Cm,
        Self::Ca,
        Self::Cv,
        Self::Ky,
        Self::Cf,
        Self::Td,
        Self::Cl,
        Self::Cn,
        Self::Cx,
        Self::Cc,
        Self::Co,
        Self::Km,
        Self::Cg,
        Self::Cd,
        Self::Ck,
        Self::Cr,
        Self::Ci,
        Self::Hr,
        Self::Cu,
        Self::Cw,
        Self::Cy,
        Self::Cz,
        Self::Dk,
        Self::Dj,
        Self::Dm,
        Self::Do,
        Self::Ec,
        Self::Eg,
        Self::Sv,
        Self::Gq,
        Self::Er,
        Self::Ee,
        Self::Et,
        Self::Fk,
        Self::Fo,
        Self::Fj,
        Self::Fi,
        Self::Fr,
        Self::Gf,
        Self::Pf,
        Self::Tf,
        Self::Ga,
        Self::Gm,
        Self::Ge,
        Self::De,
        Self::Gh,
        Self::Gi,
        Self::Gr,
        Self::Gl,
        Self::Gd,
        Self::Gp,
        Self::Gu,
        Self::Gt,
        Self::Gg,
        Self::Gn,
        Self::Gw,
        Self::Gy,
        Self::Ht,
        Self::Hm,
        Self::Va,
        Self::Hn,
        Self::Hk,
        Self::Hu,
        Self::Is,
        Self::In,
        Self::Id,
        Self::Ir,
        Self::Iq,
        Self::Ie,
        Self::Im,
        Self::Il,
        Self::It,
        Self::Jm,
        Self::Jp,
        Self::Je,
        Self::Jo,
        Self::Kz,
        Self::Ke,
        Self::Ki,
        Self::Kp,
        Self::Kr,
        Self::Xk,
        Self::Kw,
        Self::Kg,
        Self::La,
        Self::Lv,
        Self::Lb,
        Self::Ls,
        Self::Lr,
        Self::Ly,
        Self::Li,
        Self::Lt,
        Self::Lu,
        Self::Mo,
        Self::Mk,
        Self::Mg,
        Self::Mw,
        Self::My,
        Self::Mv,
        Self::Ml,
        Self::Mt,
        Self::Mh,
        Self::Mq,
        Self::Mr,
        Self::Mu,
        Self::Yt,
        Self::Mx,
        Self::Fm,
        Self::Md,
        Self::Mc,
        Self::Mn,
        Self::Me,
        Self::Ms,
        Self::Ma,
        Self::Mz,
        Self::Mm,
        Self::Na,
        Self::Nr,
        Self::Np,
        Self::Nl,
        Self::Nc,
        Self::Nz,
        Self::Ni,
        Self::Ne,
        Self::Ng,
        Self::Nu,
        Self::Nf,
        Self::Mp,
        Self::No,
        Self::Om,
        Self::Pk,
        Self::Pw,
        Self::Ps,
        Self::Pa,
        Self::Pg,
        Self::Py,
        Self::Pe,
        Self::Ph,
        Self::Pn,
        Self::Pl,
        Self::Pt,
        Self::Pr,
        Self::Qa,
        Self::Re,
        Self::Ro,
        Self::Ru,
        Self::Rw,
        Self::Bl,
        Self::Sh,
        Self::Kn,
        Self::Lc,
        Self::Mf,
        Self::Pm,
        Self::Vc,
        Self::Ws,
        Self::Sm,
        Self::St,
        Self::Sa,
        Self::Sn,
        Self::Rs,
        Self::Sc,
        Self::Sl,
        Self::Sg,
        Self::Sx,
        Self::Sk,
        Self::Si,
        Self::Sb,
        Self::So,
        Self::Za,
        Self::Gs,
        Self::Ss,
        Self::Es,
        Self::Lk,
        Self::Sd,
        Self::Sr,
        Self::Sj,
        Self::Sz,
        Self::Se,
        Self::Ch,
        Self::Sy,
        Self::Tw,
        Self::Tj,
        Self::Tz,
        Self::Th,
        Self::Tl,
        Self::Tg,
        Self::Tk,
        Self::To,
        Self::Tt,
        Self::Tn,
        Self::Tr,
        Self::Tm,
        Self::Tc,
        Self::Tv,
        Self::Ug,
        Self::Ua,
        Self::Ae,
        Self::Gb,
        Self::Us,
        Self::Um,
        Self::Uy,
        Self::Uz,
        Self::Vu,
        Self::Ve,
        Self::Vn,
        Self::Vg,
        Self::Vi,
        Self::Wf,
        Self::Eh,
        Self::Ye,
        Self::Zm,
        Self::Zw,
    ];
    /// Number of schema-defined variants (equal to `VARIANTS.len()`), excluding the
    /// [`Landescode::Unknown`] catch-all.  Stable for this schema version.
    pub const COUNT: usize = Self::VARIANTS.len();
    /// Returns an iterator over all **known** variants of `Landescode`.
    ///
    /// Yields only variants that correspond to values defined in the BO4E schema
    /// (i.e. [`Self::VARIANTS`]), never the [`Landescode::Unknown`] catch-all.
    ///
    /// # Example
    /// ```
    /// # use rubo4e::current::Landescode;
    /// // Never yields the `Unknown` catch-all, so the count matches `COUNT`.
    /// assert_eq!(Landescode::iter_known().count(), Landescode::COUNT);
    /// assert!(Landescode::iter_known().all(|v| v.is_known()));
    /// ```
    pub fn iter_known() -> impl Iterator<Item = Self> + Clone {
        Self::VARIANTS.iter().copied()
    }
    /// Returns the canonical BO4E wire string (SCREAMING_SNAKE_CASE) for this value.
    ///
    /// [`Landescode::Unknown`] renders as `"UNKNOWN"`, matching its serialized form.
    pub const fn as_wire(&self) -> &'static str {
        match self {
            Self::Af => "AF",
            Self::Ax => "AX",
            Self::Al => "AL",
            Self::Dz => "DZ",
            Self::As => "AS",
            Self::Ad => "AD",
            Self::Ao => "AO",
            Self::Ai => "AI",
            Self::Aq => "AQ",
            Self::Ag => "AG",
            Self::Ar => "AR",
            Self::Am => "AM",
            Self::Aw => "AW",
            Self::Au => "AU",
            Self::At => "AT",
            Self::Az => "AZ",
            Self::Bs => "BS",
            Self::Bh => "BH",
            Self::Bd => "BD",
            Self::Bb => "BB",
            Self::By => "BY",
            Self::Be => "BE",
            Self::Bz => "BZ",
            Self::Bj => "BJ",
            Self::Bm => "BM",
            Self::Bt => "BT",
            Self::Bo => "BO",
            Self::Bq => "BQ",
            Self::Ba => "BA",
            Self::Bw => "BW",
            Self::Bv => "BV",
            Self::Br => "BR",
            Self::Io => "IO",
            Self::Bn => "BN",
            Self::Bg => "BG",
            Self::Bf => "BF",
            Self::Bi => "BI",
            Self::Kh => "KH",
            Self::Cm => "CM",
            Self::Ca => "CA",
            Self::Cv => "CV",
            Self::Ky => "KY",
            Self::Cf => "CF",
            Self::Td => "TD",
            Self::Cl => "CL",
            Self::Cn => "CN",
            Self::Cx => "CX",
            Self::Cc => "CC",
            Self::Co => "CO",
            Self::Km => "KM",
            Self::Cg => "CG",
            Self::Cd => "CD",
            Self::Ck => "CK",
            Self::Cr => "CR",
            Self::Ci => "CI",
            Self::Hr => "HR",
            Self::Cu => "CU",
            Self::Cw => "CW",
            Self::Cy => "CY",
            Self::Cz => "CZ",
            Self::Dk => "DK",
            Self::Dj => "DJ",
            Self::Dm => "DM",
            Self::Do => "DO",
            Self::Ec => "EC",
            Self::Eg => "EG",
            Self::Sv => "SV",
            Self::Gq => "GQ",
            Self::Er => "ER",
            Self::Ee => "EE",
            Self::Et => "ET",
            Self::Fk => "FK",
            Self::Fo => "FO",
            Self::Fj => "FJ",
            Self::Fi => "FI",
            Self::Fr => "FR",
            Self::Gf => "GF",
            Self::Pf => "PF",
            Self::Tf => "TF",
            Self::Ga => "GA",
            Self::Gm => "GM",
            Self::Ge => "GE",
            Self::De => "DE",
            Self::Gh => "GH",
            Self::Gi => "GI",
            Self::Gr => "GR",
            Self::Gl => "GL",
            Self::Gd => "GD",
            Self::Gp => "GP",
            Self::Gu => "GU",
            Self::Gt => "GT",
            Self::Gg => "GG",
            Self::Gn => "GN",
            Self::Gw => "GW",
            Self::Gy => "GY",
            Self::Ht => "HT",
            Self::Hm => "HM",
            Self::Va => "VA",
            Self::Hn => "HN",
            Self::Hk => "HK",
            Self::Hu => "HU",
            Self::Is => "IS",
            Self::In => "IN",
            Self::Id => "ID",
            Self::Ir => "IR",
            Self::Iq => "IQ",
            Self::Ie => "IE",
            Self::Im => "IM",
            Self::Il => "IL",
            Self::It => "IT",
            Self::Jm => "JM",
            Self::Jp => "JP",
            Self::Je => "JE",
            Self::Jo => "JO",
            Self::Kz => "KZ",
            Self::Ke => "KE",
            Self::Ki => "KI",
            Self::Kp => "KP",
            Self::Kr => "KR",
            Self::Xk => "XK",
            Self::Kw => "KW",
            Self::Kg => "KG",
            Self::La => "LA",
            Self::Lv => "LV",
            Self::Lb => "LB",
            Self::Ls => "LS",
            Self::Lr => "LR",
            Self::Ly => "LY",
            Self::Li => "LI",
            Self::Lt => "LT",
            Self::Lu => "LU",
            Self::Mo => "MO",
            Self::Mk => "MK",
            Self::Mg => "MG",
            Self::Mw => "MW",
            Self::My => "MY",
            Self::Mv => "MV",
            Self::Ml => "ML",
            Self::Mt => "MT",
            Self::Mh => "MH",
            Self::Mq => "MQ",
            Self::Mr => "MR",
            Self::Mu => "MU",
            Self::Yt => "YT",
            Self::Mx => "MX",
            Self::Fm => "FM",
            Self::Md => "MD",
            Self::Mc => "MC",
            Self::Mn => "MN",
            Self::Me => "ME",
            Self::Ms => "MS",
            Self::Ma => "MA",
            Self::Mz => "MZ",
            Self::Mm => "MM",
            Self::Na => "NA",
            Self::Nr => "NR",
            Self::Np => "NP",
            Self::Nl => "NL",
            Self::Nc => "NC",
            Self::Nz => "NZ",
            Self::Ni => "NI",
            Self::Ne => "NE",
            Self::Ng => "NG",
            Self::Nu => "NU",
            Self::Nf => "NF",
            Self::Mp => "MP",
            Self::No => "NO",
            Self::Om => "OM",
            Self::Pk => "PK",
            Self::Pw => "PW",
            Self::Ps => "PS",
            Self::Pa => "PA",
            Self::Pg => "PG",
            Self::Py => "PY",
            Self::Pe => "PE",
            Self::Ph => "PH",
            Self::Pn => "PN",
            Self::Pl => "PL",
            Self::Pt => "PT",
            Self::Pr => "PR",
            Self::Qa => "QA",
            Self::Re => "RE",
            Self::Ro => "RO",
            Self::Ru => "RU",
            Self::Rw => "RW",
            Self::Bl => "BL",
            Self::Sh => "SH",
            Self::Kn => "KN",
            Self::Lc => "LC",
            Self::Mf => "MF",
            Self::Pm => "PM",
            Self::Vc => "VC",
            Self::Ws => "WS",
            Self::Sm => "SM",
            Self::St => "ST",
            Self::Sa => "SA",
            Self::Sn => "SN",
            Self::Rs => "RS",
            Self::Sc => "SC",
            Self::Sl => "SL",
            Self::Sg => "SG",
            Self::Sx => "SX",
            Self::Sk => "SK",
            Self::Si => "SI",
            Self::Sb => "SB",
            Self::So => "SO",
            Self::Za => "ZA",
            Self::Gs => "GS",
            Self::Ss => "SS",
            Self::Es => "ES",
            Self::Lk => "LK",
            Self::Sd => "SD",
            Self::Sr => "SR",
            Self::Sj => "SJ",
            Self::Sz => "SZ",
            Self::Se => "SE",
            Self::Ch => "CH",
            Self::Sy => "SY",
            Self::Tw => "TW",
            Self::Tj => "TJ",
            Self::Tz => "TZ",
            Self::Th => "TH",
            Self::Tl => "TL",
            Self::Tg => "TG",
            Self::Tk => "TK",
            Self::To => "TO",
            Self::Tt => "TT",
            Self::Tn => "TN",
            Self::Tr => "TR",
            Self::Tm => "TM",
            Self::Tc => "TC",
            Self::Tv => "TV",
            Self::Ug => "UG",
            Self::Ua => "UA",
            Self::Ae => "AE",
            Self::Gb => "GB",
            Self::Us => "US",
            Self::Um => "UM",
            Self::Uy => "UY",
            Self::Uz => "UZ",
            Self::Vu => "VU",
            Self::Ve => "VE",
            Self::Vn => "VN",
            Self::Vg => "VG",
            Self::Vi => "VI",
            Self::Wf => "WF",
            Self::Eh => "EH",
            Self::Ye => "YE",
            Self::Zm => "ZM",
            Self::Zw => "ZW",
            Self::Unknown => "UNKNOWN",
        }
    }
    /// **Strictly** parses a BO4E wire string into a known variant.
    ///
    /// Unlike the lenient `serde` path — which maps any unrecognized value (a typo,
    /// a legacy code, or a value from a newer schema) to [`Landescode::Unknown`] —
    /// this, like [`FromStr`](std::str::FromStr), returns
    /// [`Err`](crate::error::UnknownVariant) for values not defined in this schema
    /// version, including the literal `"UNKNOWN"`.  Use it at the ingest boundary to
    /// reject bad values instead of silently degrading them.
    ///
    /// # Example
    /// ```
    /// # use rubo4e::current::Landescode;
    /// assert_eq!(Landescode::from_wire("AF"), Ok(Landescode::Af));
    /// // Out-of-schema values are rejected rather than degraded:
    /// assert!(Landescode::from_wire("NOT_A_REAL_VALUE").is_err());
    /// // …including the `Unknown` catch-all's own wire spelling:
    /// assert!(Landescode::from_wire("UNKNOWN").is_err());
    /// ```
    pub fn from_wire(s: &str) -> Result<Self, crate::error::UnknownVariant> {
        match s {
            "AF" => Ok(Self::Af),
            "AX" => Ok(Self::Ax),
            "AL" => Ok(Self::Al),
            "DZ" => Ok(Self::Dz),
            "AS" => Ok(Self::As),
            "AD" => Ok(Self::Ad),
            "AO" => Ok(Self::Ao),
            "AI" => Ok(Self::Ai),
            "AQ" => Ok(Self::Aq),
            "AG" => Ok(Self::Ag),
            "AR" => Ok(Self::Ar),
            "AM" => Ok(Self::Am),
            "AW" => Ok(Self::Aw),
            "AU" => Ok(Self::Au),
            "AT" => Ok(Self::At),
            "AZ" => Ok(Self::Az),
            "BS" => Ok(Self::Bs),
            "BH" => Ok(Self::Bh),
            "BD" => Ok(Self::Bd),
            "BB" => Ok(Self::Bb),
            "BY" => Ok(Self::By),
            "BE" => Ok(Self::Be),
            "BZ" => Ok(Self::Bz),
            "BJ" => Ok(Self::Bj),
            "BM" => Ok(Self::Bm),
            "BT" => Ok(Self::Bt),
            "BO" => Ok(Self::Bo),
            "BQ" => Ok(Self::Bq),
            "BA" => Ok(Self::Ba),
            "BW" => Ok(Self::Bw),
            "BV" => Ok(Self::Bv),
            "BR" => Ok(Self::Br),
            "IO" => Ok(Self::Io),
            "BN" => Ok(Self::Bn),
            "BG" => Ok(Self::Bg),
            "BF" => Ok(Self::Bf),
            "BI" => Ok(Self::Bi),
            "KH" => Ok(Self::Kh),
            "CM" => Ok(Self::Cm),
            "CA" => Ok(Self::Ca),
            "CV" => Ok(Self::Cv),
            "KY" => Ok(Self::Ky),
            "CF" => Ok(Self::Cf),
            "TD" => Ok(Self::Td),
            "CL" => Ok(Self::Cl),
            "CN" => Ok(Self::Cn),
            "CX" => Ok(Self::Cx),
            "CC" => Ok(Self::Cc),
            "CO" => Ok(Self::Co),
            "KM" => Ok(Self::Km),
            "CG" => Ok(Self::Cg),
            "CD" => Ok(Self::Cd),
            "CK" => Ok(Self::Ck),
            "CR" => Ok(Self::Cr),
            "CI" => Ok(Self::Ci),
            "HR" => Ok(Self::Hr),
            "CU" => Ok(Self::Cu),
            "CW" => Ok(Self::Cw),
            "CY" => Ok(Self::Cy),
            "CZ" => Ok(Self::Cz),
            "DK" => Ok(Self::Dk),
            "DJ" => Ok(Self::Dj),
            "DM" => Ok(Self::Dm),
            "DO" => Ok(Self::Do),
            "EC" => Ok(Self::Ec),
            "EG" => Ok(Self::Eg),
            "SV" => Ok(Self::Sv),
            "GQ" => Ok(Self::Gq),
            "ER" => Ok(Self::Er),
            "EE" => Ok(Self::Ee),
            "ET" => Ok(Self::Et),
            "FK" => Ok(Self::Fk),
            "FO" => Ok(Self::Fo),
            "FJ" => Ok(Self::Fj),
            "FI" => Ok(Self::Fi),
            "FR" => Ok(Self::Fr),
            "GF" => Ok(Self::Gf),
            "PF" => Ok(Self::Pf),
            "TF" => Ok(Self::Tf),
            "GA" => Ok(Self::Ga),
            "GM" => Ok(Self::Gm),
            "GE" => Ok(Self::Ge),
            "DE" => Ok(Self::De),
            "GH" => Ok(Self::Gh),
            "GI" => Ok(Self::Gi),
            "GR" => Ok(Self::Gr),
            "GL" => Ok(Self::Gl),
            "GD" => Ok(Self::Gd),
            "GP" => Ok(Self::Gp),
            "GU" => Ok(Self::Gu),
            "GT" => Ok(Self::Gt),
            "GG" => Ok(Self::Gg),
            "GN" => Ok(Self::Gn),
            "GW" => Ok(Self::Gw),
            "GY" => Ok(Self::Gy),
            "HT" => Ok(Self::Ht),
            "HM" => Ok(Self::Hm),
            "VA" => Ok(Self::Va),
            "HN" => Ok(Self::Hn),
            "HK" => Ok(Self::Hk),
            "HU" => Ok(Self::Hu),
            "IS" => Ok(Self::Is),
            "IN" => Ok(Self::In),
            "ID" => Ok(Self::Id),
            "IR" => Ok(Self::Ir),
            "IQ" => Ok(Self::Iq),
            "IE" => Ok(Self::Ie),
            "IM" => Ok(Self::Im),
            "IL" => Ok(Self::Il),
            "IT" => Ok(Self::It),
            "JM" => Ok(Self::Jm),
            "JP" => Ok(Self::Jp),
            "JE" => Ok(Self::Je),
            "JO" => Ok(Self::Jo),
            "KZ" => Ok(Self::Kz),
            "KE" => Ok(Self::Ke),
            "KI" => Ok(Self::Ki),
            "KP" => Ok(Self::Kp),
            "KR" => Ok(Self::Kr),
            "XK" => Ok(Self::Xk),
            "KW" => Ok(Self::Kw),
            "KG" => Ok(Self::Kg),
            "LA" => Ok(Self::La),
            "LV" => Ok(Self::Lv),
            "LB" => Ok(Self::Lb),
            "LS" => Ok(Self::Ls),
            "LR" => Ok(Self::Lr),
            "LY" => Ok(Self::Ly),
            "LI" => Ok(Self::Li),
            "LT" => Ok(Self::Lt),
            "LU" => Ok(Self::Lu),
            "MO" => Ok(Self::Mo),
            "MK" => Ok(Self::Mk),
            "MG" => Ok(Self::Mg),
            "MW" => Ok(Self::Mw),
            "MY" => Ok(Self::My),
            "MV" => Ok(Self::Mv),
            "ML" => Ok(Self::Ml),
            "MT" => Ok(Self::Mt),
            "MH" => Ok(Self::Mh),
            "MQ" => Ok(Self::Mq),
            "MR" => Ok(Self::Mr),
            "MU" => Ok(Self::Mu),
            "YT" => Ok(Self::Yt),
            "MX" => Ok(Self::Mx),
            "FM" => Ok(Self::Fm),
            "MD" => Ok(Self::Md),
            "MC" => Ok(Self::Mc),
            "MN" => Ok(Self::Mn),
            "ME" => Ok(Self::Me),
            "MS" => Ok(Self::Ms),
            "MA" => Ok(Self::Ma),
            "MZ" => Ok(Self::Mz),
            "MM" => Ok(Self::Mm),
            "NA" => Ok(Self::Na),
            "NR" => Ok(Self::Nr),
            "NP" => Ok(Self::Np),
            "NL" => Ok(Self::Nl),
            "NC" => Ok(Self::Nc),
            "NZ" => Ok(Self::Nz),
            "NI" => Ok(Self::Ni),
            "NE" => Ok(Self::Ne),
            "NG" => Ok(Self::Ng),
            "NU" => Ok(Self::Nu),
            "NF" => Ok(Self::Nf),
            "MP" => Ok(Self::Mp),
            "NO" => Ok(Self::No),
            "OM" => Ok(Self::Om),
            "PK" => Ok(Self::Pk),
            "PW" => Ok(Self::Pw),
            "PS" => Ok(Self::Ps),
            "PA" => Ok(Self::Pa),
            "PG" => Ok(Self::Pg),
            "PY" => Ok(Self::Py),
            "PE" => Ok(Self::Pe),
            "PH" => Ok(Self::Ph),
            "PN" => Ok(Self::Pn),
            "PL" => Ok(Self::Pl),
            "PT" => Ok(Self::Pt),
            "PR" => Ok(Self::Pr),
            "QA" => Ok(Self::Qa),
            "RE" => Ok(Self::Re),
            "RO" => Ok(Self::Ro),
            "RU" => Ok(Self::Ru),
            "RW" => Ok(Self::Rw),
            "BL" => Ok(Self::Bl),
            "SH" => Ok(Self::Sh),
            "KN" => Ok(Self::Kn),
            "LC" => Ok(Self::Lc),
            "MF" => Ok(Self::Mf),
            "PM" => Ok(Self::Pm),
            "VC" => Ok(Self::Vc),
            "WS" => Ok(Self::Ws),
            "SM" => Ok(Self::Sm),
            "ST" => Ok(Self::St),
            "SA" => Ok(Self::Sa),
            "SN" => Ok(Self::Sn),
            "RS" => Ok(Self::Rs),
            "SC" => Ok(Self::Sc),
            "SL" => Ok(Self::Sl),
            "SG" => Ok(Self::Sg),
            "SX" => Ok(Self::Sx),
            "SK" => Ok(Self::Sk),
            "SI" => Ok(Self::Si),
            "SB" => Ok(Self::Sb),
            "SO" => Ok(Self::So),
            "ZA" => Ok(Self::Za),
            "GS" => Ok(Self::Gs),
            "SS" => Ok(Self::Ss),
            "ES" => Ok(Self::Es),
            "LK" => Ok(Self::Lk),
            "SD" => Ok(Self::Sd),
            "SR" => Ok(Self::Sr),
            "SJ" => Ok(Self::Sj),
            "SZ" => Ok(Self::Sz),
            "SE" => Ok(Self::Se),
            "CH" => Ok(Self::Ch),
            "SY" => Ok(Self::Sy),
            "TW" => Ok(Self::Tw),
            "TJ" => Ok(Self::Tj),
            "TZ" => Ok(Self::Tz),
            "TH" => Ok(Self::Th),
            "TL" => Ok(Self::Tl),
            "TG" => Ok(Self::Tg),
            "TK" => Ok(Self::Tk),
            "TO" => Ok(Self::To),
            "TT" => Ok(Self::Tt),
            "TN" => Ok(Self::Tn),
            "TR" => Ok(Self::Tr),
            "TM" => Ok(Self::Tm),
            "TC" => Ok(Self::Tc),
            "TV" => Ok(Self::Tv),
            "UG" => Ok(Self::Ug),
            "UA" => Ok(Self::Ua),
            "AE" => Ok(Self::Ae),
            "GB" => Ok(Self::Gb),
            "US" => Ok(Self::Us),
            "UM" => Ok(Self::Um),
            "UY" => Ok(Self::Uy),
            "UZ" => Ok(Self::Uz),
            "VU" => Ok(Self::Vu),
            "VE" => Ok(Self::Ve),
            "VN" => Ok(Self::Vn),
            "VG" => Ok(Self::Vg),
            "VI" => Ok(Self::Vi),
            "WF" => Ok(Self::Wf),
            "EH" => Ok(Self::Eh),
            "YE" => Ok(Self::Ye),
            "ZM" => Ok(Self::Zm),
            "ZW" => Ok(Self::Zw),
            other => Err(crate::error::UnknownVariant::new(other)),
        }
    }
    /// Returns `true` if this value is the forward-compatibility
    /// [`Landescode::Unknown`] catch-all (an out-of-schema value).
    pub const fn is_unknown(&self) -> bool {
        matches!(self, Self::Unknown)
    }
    /// Returns `true` if this value is a known, schema-defined variant.
    pub const fn is_known(&self) -> bool {
        !self.is_unknown()
    }
}
impl std::fmt::Display for Landescode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_wire())
    }
}
impl AsRef<str> for Landescode {
    fn as_ref(&self) -> &str {
        self.as_wire()
    }
}
/// Strict: accepts exactly the wire values defined in this schema version and
/// rejects anything else, including `"UNKNOWN"`. Same as
/// [`Landescode::from_wire`].
impl std::str::FromStr for Landescode {
    type Err = crate::error::UnknownVariant;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_wire(s)
    }
}
#[cfg(feature = "versioned")]
impl crate::bo4e_enum_sealed::Sealed for Landescode {}
#[cfg(feature = "versioned")]
impl crate::Bo4eEnum for Landescode {
    const VARIANTS: &'static [Self] = Self::VARIANTS;
    const COUNT: usize = Self::COUNT;
    fn as_wire(&self) -> &'static str {
        Self::as_wire(self)
    }
    fn from_wire(s: &str) -> Result<Self, crate::error::UnknownVariant> {
        Self::from_wire(s)
    }
    fn is_unknown(&self) -> bool {
        Self::is_unknown(self)
    }
}
#[cfg(feature = "versioned")]
impl crate::Bo4eStrict for Landescode {
    fn collect_unknown_enums(&self, path: &str, out: &mut Vec<String>) {
        if self.is_unknown() {
            out.push(path.to_owned());
        }
    }
}
#[cfg(test)]
impl proptest::arbitrary::Arbitrary for Landescode {
    type Parameters = ();
    type Strategy = proptest::strategy::BoxedStrategy<Self>;
    fn arbitrary_with(_: Self::Parameters) -> Self::Strategy {
        use proptest::prelude::*;
        proptest::sample::select(Self::VARIANTS.to_vec()).boxed()
    }
}
