function test_pkg(folder)
    % TEST_PKG Install and exercise an archive without using checkout bindings.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    addpath(fullfile(root, 'matlab', 'pkg'));
    addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
            fullfile(root, 'target', 'matlab'));
    rmpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests');
    mex_file = which('ricemath_energybasic_mex');
    archive = build_pkg(fullfile(folder, 'build'), mex_file);
    assert(exist(archive, 'file'), 2);
    pkg('prefix', fullfile(folder, 'installed'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'packages'));
    pkg('install', '-local', archive);
    rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
           fileparts(mex_file));
    clear ricemath_energybasic_mex;
    pkg('load', 'ricemath-energybasic');
    installed = which('ricemath_energybasic_mex');
    assert(strncmp(installed, folder, numel(folder)), 'MEX must come from temporary install');
    assert(ricemath.energybasic.hdd_mean(0, 10, 18), 13);
    assert(ricemath.energybasic.hdd_mean(single(0), 10, 18), single(13));
    pkg('unload', 'ricemath-energybasic');
    pkg('uninstall', '-local', 'ricemath-energybasic');
end

%!test
%! % Given an archive, install and load it in a separate process and temporary prefix.
%! folder = tempname();
%! mkdir(folder);
%! cleanup = onCleanup(@() rmdir(folder, 's'));
%! command = sprintf(['octave --no-gui --no-window-system --norc --quiet ', ...
%!                    '--eval "addpath(''matlab/tests'', ''matlab/src'', ', ...
%!                    '''matlab/generated'', ''target/matlab''); test_pkg(''%s'');"'], folder);
%! [status, output] = system(command);
%! assert(status == 0, output);
