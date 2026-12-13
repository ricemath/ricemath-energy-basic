function test_docs(document)
    % TEST_DOCS Keep the documented script, output and API equal to the binding.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        document = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    script = fullfile(root, 'matlab', 'examples', 'example.m');
    block = regexp(document, '```matlab\n([\s\S]*?)```', 'tokens', 'once');
    assert(~isempty(block), 'Missing MATLAB example block');
    assert(block{1}, fileread(script));
    marker = '<!-- expected output of matlab/examples/example.m -->';
    expected = regexp(document, [marker, '\s*```text\n([\s\S]*?)```'], 'tokens', 'once');
    assert(~isempty(expected), 'Missing expected output block');
    actual = evalc('eval(fileread(script))');
    want = strsplit(expected{1}, '\n', 'collapsedelimiters', false);
    got = strsplit(actual, '\n', 'collapsedelimiters', false);
    assert(numel(got), numel(want), 'Example output line count');
    for index = 1:numel(want)
        assert(strcmp(got{index}, want{index}), ...
               sprintf('Example output line %d: expected "%s", got "%s"', ...
                       index, want{index}, got{index}));
    end
    check_examples(document);
    [status, output] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status, 0);
    for name = strsplit(strtrim(output), '\n')
        assert(~isempty(strfind(document, ['`rm_energybasic_', name{1}, '`'])), ...
               ['Missing documented C export ', name{1}]);
        assert(~isempty(strfind(document, ['`ricemath.energybasic.', name{1}, '('])), ...
               ['Missing documented MATLAB call ', name{1}]);
    end
end

%!test
%! % Given the example and API list, the document matches both when checked.
%! test_docs();

%!test
%! % Given an edited output line, the checker fails and names that line.
%! document = fileread('docs/matlab.md');
%! document = strrep(document, 'hdd_met_office 4.125', 'hdd_met_office changed');
%! try
%!     test_docs(document);
%!     error('test:missing', 'Expected changed output failure');
%! catch fault
%!     assert(~isempty(strfind(fault.message, 'Example output line 1')));
%! end

function check_examples(document)
    % CHECK_EXAMPLES Run each matlab block that a text block follows and compare the output.
    pairs = regexp(document, ...
                   '```matlab\n((?:(?!```)[\s\S])*)```\n\n```text\n((?:(?!```)[\s\S])*)```', ...
                   'tokens');
    sections = numel(regexp(document, '\n- \*\*Example:\*\*\n', 'match'));
    assert(sections >= 32, 'Each function section needs an example');
    assert(numel(pairs) >= sections + 1, 'Each example needs an output block');
    for index = 1:numel(pairs)
        actual = evalc(pairs{index}{1});
        assert(strcmp(actual, pairs{index}{2}), ...
               sprintf('Page example %d: expected "%s", got "%s"', index, ...
                       strtrim(pairs{index}{2}), strtrim(actual)));
    end
end

%!test
%! % Given an edited function example output, the checker fails and names the example.
%! document = fileread('docs/matlab.md');
%! mark = ['```text', char(10)];
%! document = strrep(document, [mark, '8', char(10)], [mark, '9', char(10)]);
%! try
%!     test_docs(document);
%!     error('test:missing', 'Expected changed output failure');
%! catch fault
%!     assert(~isempty(strfind(fault.message, 'Page example')));
%! end
