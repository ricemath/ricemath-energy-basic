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
    members = untar(archive, fullfile(folder, 'inspect'));
    assert(~isempty(members));
    package = fullfile(folder, 'inspect', 'ricemath-energybasic-0.1.0');
    for name = {'LICENSE-MIT', 'LICENSE-APACHE'}
        assert(fileread(fullfile(package, name{1})), fileread(fullfile(root, name{1})));
    end
    assert(fileread(fullfile(package, 'DESCRIPTION')), ...
           fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION')));
    index = fileread(fullfile(package, 'INDEX'));
    for name = ricemath_energybasic_mex('functions')
        assert(~isempty(strfind(index, ['ricemath.energybasic.', name{1}])));
    end
    assert(numel(dir(fullfile(folder, 'build'))), 3, 'Only the archive remains');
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

%!test
%! % Given a checkout output path, reject it before creating any directory.
%! previous_path = path();
%! cleanup = onCleanup(@() path(previous_path));
%! addpath(fullfile(pwd, 'matlab', 'pkg'));
%! folder = tempname(fullfile(pwd, 'matlab'));
%! try
%!     build_pkg(folder, which('ricemath_energybasic_mex'));
%!     error('test:missing', 'Expected checkout output rejection');
%! catch fault
%!     assert(~isempty(strfind(fault.message, 'outside the checkout')));
%! end
%! assert(~exist(folder, 'dir'));
