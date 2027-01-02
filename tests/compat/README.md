# Documents from the other implementations

Every JSON file here is real output, written by the programs in `generate/`.
`tests/compat.rs` pins what this crate reads from each.

| Directory | Written by | Envelope | Decimals | Enums |
|---|---|---|---|---|
| `python/` | `bo4e` 202607.1.0 (PyPI) | `_typ`, `_version` | strings | names |
| `go/` | go-bo4e `521da94` (after v0.74.0) | `boTyp`, `versionStruktur` | strings | names |
| `dotnet/` | BO4E.NET `88fe46b` (after 0.55.0) | `boTyp`, `versionStruktur` | numbers | names |
| `dotnet/marktlokation_plain.json` | the same, without the library's serializer options | | numbers | integers |

go-bo4e and BO4E.NET implement an older model than the published schema. What
the two have in common is read into fields; the rest is kept as extension data.

## Writing them again

`just compat-python` does the Python part and also lets BO4E-python read what
rubo4e writes. By hand:

```bash
# Python
python -m venv .venv && .venv/bin/pip install bo4e==202607.1.0
.venv/bin/python tests/compat/generate/python.py tests/compat/python
.venv/bin/python tests/compat/generate/python_types.py tests/compat/python

# Go, inside a checkout of github.com/Hochfrequenz/go-bo4e
mkdir -p internal/gen && cp "$RUBO4E/tests/compat/generate/main.go" internal/gen/
go run ./internal/gen "$RUBO4E/tests/compat/go"

# .NET, in a console project that references BO4E/BO4E.csproj of a checkout of
# github.com/Hochfrequenz/BO4E-dotnet, with generate/Program.cs as its program
dotnet run -- "$RUBO4E/tests/compat/dotnet"
```
