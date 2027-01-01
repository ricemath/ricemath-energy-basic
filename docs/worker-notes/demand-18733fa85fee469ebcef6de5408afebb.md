I will fix the pyright narrowing error in the worked examples test.
I will inspect its gate invocation and preserve its existing parsing behavior.
Then I will run the focused examples tests and Python lint checks.
The focused examples page pytest passed (3 tests); Ruff check and format check passed.
The initial lint rejected an explicit AssertionError; replacing it with pytest.fail resolved the lint while preserving the heading message.
Final action: inspect the diff and leave the narrowed optional result handling in place.
