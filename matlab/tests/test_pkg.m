function test_pkg()
    % TEST_PKG Install and exercise an archive without using checkout bindings.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    previous_path = path();
    [previous_prefix, previous_arch] = pkg('prefix');
    previous_list = pkg('local_list');
    folder = tempname();
    mkdir(folder);
    cleanup = onCleanup(@() restore_package(folder, previous_path, previous_prefix, ...
                                           previous_arch, previous_list));
    addpath(fullfile(root, 'matlab', 'pkg'));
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

function restore_package(folder, previous_path, prefix, arch, list)
    % Restore caller settings even when an install or assertion fails.
    clear ricemath_energybasic_mex;
    path(previous_path);
    pkg('prefix', prefix, arch);
    pkg('local_list', list);
    if exist(folder, 'dir')
        rmdir(folder, 's');
    end
end

%!test
%! % Given an archive, install and load it from an isolated temporary prefix.
%! test_pkg();
