function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage a binary Octave package under out_dir, outside the checkout.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    assert(exist(mex_file, 'file') ~= 0, 'MEX file does not exist');
    mex_file = canonicalize_file_name(mex_file);
    out_dir = outside_checkout(out_dir, root);
    if ~exist(out_dir, 'dir')
        mkdir(out_dir);
    end
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, 'Version: ([^\n]+)', 'tokens', 'once');
    manifest = fileread(fullfile(root, 'Cargo.toml'));
    core_version = regexp(manifest, 'version = "([^"]+)"', 'tokens', 'once');
    assert(version{1}, core_version{1});
    name = ['ricemath-energybasic-', version{1}];
    staging = tempname(out_dir);
    mkdir(staging);
    cleanup = onCleanup(@() rmdir(staging, 's'));
    package = fullfile(staging, name);
    mkdir(package);
    copyfile(fullfile(root, 'matlab', 'src'), fullfile(package, 'inst'));
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), ...
             fullfile(package, 'inst', '+ricemath'));
    copyfile(mex_file, fullfile(package, 'inst', ['ricemath_energybasic_mex.', mexext()]));
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), package);
    copyfile(fullfile(root, 'LICENSE-APACHE'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    write_index(root, package);
    archive = fullfile(out_dir, [name, '.tar.gz']);
    tar(archive, {name}, staging);
end

function write_index(root, package)
    % Generate package help entries from the same export list as the wrappers.
    previous = pwd();
    cleanup = onCleanup(@() cd(previous));
    cd(root);
    [status, output] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status, 0, 'Cannot list the generated bindings');
    file = fopen(fullfile(package, 'INDEX'), 'w');
    assert(file >= 0, 'Cannot write package INDEX');
    close_file = onCleanup(@() fclose(file));
    fprintf(file, 'ricemath-energybasic >> Building energy calculations\n');
    fprintf(file, 'Building energy\n');
    for name = strsplit(strtrim(output), '\n')
        fprintf(file, ' ricemath.energybasic.%s\n', name{1});
    end
    fprintf(file, ' ricemath.energybasic.version\n');
end

function destination = outside_checkout(destination, root)
    % Resolve existing ancestors before creating anything, including through symlinks.
    destination = make_absolute_filename(destination);
    suffix = {};
    while ~exist(destination, 'dir')
        [parent, leaf, extension] = fileparts(destination);
        assert(~strcmp(parent, destination), 'Cannot resolve output directory');
        suffix = [{[leaf, extension]}, suffix];
        destination = parent;
    end
    destination = fullfile(canonicalize_file_name(destination), suffix{:});
    assert(~strcmp(destination, root) && ...
           ~strncmp(destination, [root, filesep], numel(root) + 1), ...
           'Package output must be outside the checkout');
end
