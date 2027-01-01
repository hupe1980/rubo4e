// Writes go/*.json with the real go-bo4e: run inside a checkout of it,
// main.go <output directory>
package main

import (
	"encoding/json"
	"os"
	"path/filepath"
	"time"

	"github.com/hochfrequenz/go-bo4e/bo"
	"github.com/hochfrequenz/go-bo4e/com"
	"github.com/hochfrequenz/go-bo4e/enum/botyp"
	"github.com/hochfrequenz/go-bo4e/enum/energierichtung"
	"github.com/hochfrequenz/go-bo4e/enum/mengeneinheit"
	"github.com/hochfrequenz/go-bo4e/enum/netzebene"
	"github.com/hochfrequenz/go-bo4e/enum/rechnungstyp"
	"github.com/hochfrequenz/go-bo4e/enum/sparte"
	"github.com/hochfrequenz/go-bo4e/enum/waehrungscode"
	"github.com/shopspring/decimal"
)

func main() {
	eur := func(s string) com.Betrag {
		return com.Betrag{Wert: decimal.RequireFromString(s), Waehrung: waehrungscode.EUR}
	}
	envelope := func(typ botyp.BOTyp) bo.Geschaeftsobjekt {
		return bo.Geschaeftsobjekt{BoTyp: typ, VersionStruktur: "1"}
	}
	einsp, kwh := energierichtung.EINSP, mengeneinheit.KWH
	documents := map[string]any{
		"marktlokation": bo.Marktlokation{
			Geschaeftsobjekt: envelope(botyp.MARKTLOKATION),
			MarktlokationsId: "51238696781",
			Sparte:           sparte.STROM,
			Energierichtung:  &einsp,
			Netzebene:        netzebene.NSP,
			Lokationsadresse: &com.Adresse{Postleitzahl: "10115", Ort: "Berlin"},
		},
		"rechnung": bo.Rechnung{
			Geschaeftsobjekt: envelope(botyp.RECHNUNG),
			Rechnungsnummer:  "INV-2025-007",
			Rechnungstyp:     rechnungstyp.ABSCHLUSSRECHNUNG,
			Rechnungsdatum:   time.Date(2025, 4, 2, 0, 0, 0, 0, time.UTC),
			GesamtNetto:      eur("500.00"),
			GesamtSteuer:     eur("95.00"),
			GesamtBrutto:     eur("595.00"),
			Rechnungspositionen: []com.Rechnungsposition{{
				Positionsnummer: 1,
				PositionsMenge:  com.Menge{Wert: decimal.RequireFromString("1000"), Einheit: &kwh},
			}},
		},
	}
	for name, document := range documents {
		text, err := json.MarshalIndent(document, "", "  ")
		if err != nil {
			panic(err)
		}
		if err := os.WriteFile(filepath.Join(os.Args[1], name+".json"), append(text, '\n'), 0o644); err != nil {
			panic(err)
		}
	}
}
