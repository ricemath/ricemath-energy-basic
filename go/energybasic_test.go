package energybasic

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-energy-basic-rust/go/internal/fixture"
)

func TestVersionAndModule(t *testing.T) {
	cargo, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !slices.Contains(strings.Split(string(cargo), "\n"), `version = "`+Version+`"`) {
		t.Fatal("Version differs from Cargo.toml")
	}
	mod, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(mod) != "module github.com/ricemath/ricemath-energy-basic-rust/go\n\ngo 1.24\n" {
		t.Fatalf("unexpected module: %s", mod)
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum must not exist: %v", err)
	}
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "base", Reason: "must be finite"}
	noValue := &NoValueError{Reason: "overflow"}
	for _, tc := range []struct {
		err   error
		own   error
		other error
		text  string
	}{
		{invalid, ErrInvalidInput, ErrNoValue, "invalid input base: must be finite"},
		{noValue, ErrNoValue, ErrInvalidInput, "no value: overflow"},
	} {
		wrapped := fmt.Errorf("wrapped: %w", tc.err)
		if tc.err.Error() != tc.text || !errors.Is(wrapped, tc.own) || errors.Is(wrapped, tc.other) {
			t.Fatalf("incorrect error behavior: %v", wrapped)
		}
	}
	var gotInvalid *InvalidInputError
	if !errors.As(fmt.Errorf("wrapped: %w", invalid), &gotInvalid) || *gotInvalid != *invalid {
		t.Fatal("InvalidInputError fields not preserved")
	}
	var gotNoValue *NoValueError
	if !errors.As(fmt.Errorf("wrapped: %w", noValue), &gotNoValue) || *gotNoValue != *noValue {
		t.Fatal("NoValueError fields not preserved")
	}
}

func TestFixtureTables(t *testing.T) {
	columns := strings.Split("function\tvariant\targs\tlist\terror\to\tscale\tk\tx", "\t")
	for _, name := range []string{"values.tsv", "values_f32.tsv"} {
		t.Run(name, func(t *testing.T) {
			table, err := fixture.Read(filepath.Join("..", "tests", "fixtures", name))
			if err != nil {
				t.Fatal(err)
			}
			if len(table.Rows) != 2286 || !slices.Equal(table.Columns, columns) {
				t.Fatalf("unexpected table: columns %v, rows %d", table.Columns, len(table.Rows))
			}
			for i, name := range columns {
				if table.Col(name) != i {
					t.Fatalf("incorrect column index for %s", name)
				}
			}
			if table.Col("absent") != -1 {
				t.Fatal("missing column found")
			}
		})
	}
}

func TestFixtureReadErrors(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	if _, err := fixture.Read(path); err == nil {
		t.Fatal("missing file accepted")
	}
	for _, content := range []string{"a\tb\n1\n", "a\tb\n1\t2\t3\n", "# comment\n", ""} {
		if err := os.WriteFile(path, []byte(content), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatalf("malformed table accepted: %q", content)
		}
	}
	if err := os.WriteFile(path, []byte("# comment\r\na\tb\r\n1\t2"), 0o600); err != nil {
		t.Fatal(err)
	}
	if table, err := fixture.Read(path); err != nil || len(table.Rows) != 1 {
		t.Fatalf("CRLF or missing final newline rejected: %v", err)
	}
}

func TestFixtureFloat(t *testing.T) {
	for _, field := range []string{"1.25", "nan", "inf", "-inf"} {
		v, ok, err := fixture.Float(field)
		if err != nil || !ok || (field == "nan" && !math.IsNaN(v)) ||
			(field == "inf" && !math.IsInf(v, 1)) || (field == "-inf" && !math.IsInf(v, -1)) ||
			(field == "1.25" && v != 1.25) {
			t.Fatalf("Float(%q) = %v, %v, %v", field, v, ok, err)
		}
	}
	if _, ok, err := fixture.Float("-"); ok || err != nil {
		t.Fatal("missing scalar not recognized")
	}
	if _, _, err := fixture.Float("bad"); err == nil {
		t.Fatal("invalid scalar accepted")
	}
}

func TestFixtureFloats(t *testing.T) {
	if values, err := fixture.Floats("1;2", ";"); err != nil || !slices.Equal(values, []float64{1, 2}) {
		t.Fatalf("list parse: %v, %v", values, err)
	}
	if values, err := fixture.Floats("-", ";"); err != nil || len(values) != 0 {
		t.Fatal("missing list not recognized")
	}
	for _, field := range []string{"1;bad", "1;-", ""} {
		if _, err := fixture.Floats(field, ";"); err == nil {
			t.Fatalf("invalid list accepted: %q", field)
		}
	}
}
