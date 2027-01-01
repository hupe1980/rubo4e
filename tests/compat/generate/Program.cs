// Writes dotnet/*.json with the real BO4E.net: a console project that
// references BO4E/BO4E.csproj of a checkout, run with <output directory>.
using System.Text.Json;
using BO4E.BO;
using BO4E.COM;
using BO4E.ENUM;
using BO4E.meta.LenientConverters;

// The options the library supplies, and the serializer's own, which write
// every enum as its number.
var options = new JsonSerializerOptions(LenientParsing.MOST_LENIENT.GetJsonSerializerOptions()) { WriteIndented = true };
var plain = new JsonSerializerOptions { WriteIndented = true };
Betrag Eur(decimal wert) => new() { Wert = wert, Waehrung = Waehrungscode.EUR };

var malo = new Marktlokation
{
    MarktlokationsId = "51238696781",
    Sparte = Sparte.STROM,
    Energierichtung = Energierichtung.EINSP,
    Netzebene = Netzebene.NSP,
    Lokationsadresse = new Adresse { Postleitzahl = "10115", Ort = "Berlin" },
};
var rechnung = new Rechnung
{
    Rechnungsnummer = "RE-2025-3",
    Rechnungsdatum = new DateTimeOffset(2025, 4, 2, 0, 0, 0, TimeSpan.Zero),
    Faelligkeitsdatum = new DateTimeOffset(2025, 4, 16, 0, 0, 0, TimeSpan.Zero),
    Gesamtnetto = Eur(500.00m),
    Gesamtsteuer = Eur(95.00m),
    Gesamtbrutto = Eur(595.00m),
};
File.WriteAllText(Path.Combine(args[0], "marktlokation.json"), JsonSerializer.Serialize(malo, options) + "\n");
File.WriteAllText(Path.Combine(args[0], "rechnung.json"), JsonSerializer.Serialize(rechnung, options) + "\n");
File.WriteAllText(Path.Combine(args[0], "marktlokation_plain.json"), JsonSerializer.Serialize(malo, plain) + "\n");
