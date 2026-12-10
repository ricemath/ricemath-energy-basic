// Package fixture reads the shared tab-separated reference tables.
package fixture

import (
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
)

// Table holds column names and rows in file order.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read skips comment lines and requires each row to match the header width.
func Read(path string) (*Table, error) {
	data, err := fs.ReadFile(os.DirFS(filepath.Dir(path)), filepath.Base(path))
	if err != nil {
		return nil, fmt.Errorf("read fixture: %w", err)
	}
	return Parse(data)
}

// Parse reads a table from bytes with the rules of Read.
func Parse(data []byte) (*Table, error) {
	table := &Table{}
	for i, line := range strings.Split(strings.TrimSuffix(string(data), "\n"), "\n") {
		line = strings.TrimSuffix(line, "\r")
		if strings.HasPrefix(line, "#") {
			continue
		}
		if table.Columns == nil {
			if line == "" {
				return nil, fmt.Errorf("fixture has an empty header")
			}
			table.Columns = strings.Split(line, "\t")
			continue
		}
		row := strings.Split(line, "\t")
		if len(row) != len(table.Columns) {
			return nil, fmt.Errorf("fixture line %d: got %d fields, want %d", i+1, len(row), len(table.Columns))
		}
		table.Rows = append(table.Rows, row)
	}
	if table.Columns == nil {
		return nil, fmt.Errorf("fixture has no header")
	}
	return table, nil
}

// Col returns the column index, or -1 when absent.
func (t *Table) Col(name string) int {
	return slices.Index(t.Columns, name)
}

// Float parses a scalar; a dash denotes an absent value.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	if err != nil {
		return 0, false, fmt.Errorf("fixture scalar %q: %w", field, err)
	}
	return v, true, nil
}

// Floats parses a separated list; a dash denotes no list.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	fields := strings.Split(field, sep)
	values := make([]float64, len(fields))
	for i, f := range fields {
		v, ok, err := Float(f)
		if err != nil {
			return nil, err
		}
		if !ok {
			return nil, fmt.Errorf("fixture list item %d is absent", i)
		}
		values[i] = v
	}
	return values, nil
}
