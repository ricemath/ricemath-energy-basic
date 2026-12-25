function failures = run_tests()
    % RUN_TESTS Run the Octave binding tests and return a failure count.
    % Copyright (c) 2026 Kevin J. Rice
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    failures = 0;
    for index = 1:numel(files)
        [passed, total] = test(fullfile(files(index).folder, files(index).name), 'quiet');
        failures = failures + total - passed;
        if passed < total
            printf('FAILED %s: %d of %d tests passed\n', files(index).name, passed, total);
            % Rerun verbosely so the failing test name and message reach the log.
            test(fullfile(files(index).folder, files(index).name), 'verbose');
        end
    end
end
