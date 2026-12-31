function info = what(folder)
% WHAT  List files by extension in a folder.
%   INFO = what lists files in the current folder; INFO = what(FOLDER)
%   lists files in FOLDER. INFO is a struct with scalar field 'path' and
%   cell-array-of-names fields 'm', 'mat', 'mlx', 'mlapp', 'p',
%   'mlappinstall', 'mlpkginstall', 'slx', and 'mdl' (file names include
%   their extension, sorted alphabetically, subdirectories excluded).
if nargin < 1 || isempty(folder)
    folder = pwd;
end
if isstring(folder)
    folder = char(folder);
end
if ~ischar(folder)
    error('Adytum:InvalidArgument', 'what: FOLDER must be a character vector');
end
if exist(folder, 'dir') ~= 7
    error('Adytum:InvalidArgument', 'what: folder does not exist');
end
info = struct();
info.path = folder;
info.m = list_ext(folder, '.m');
info.mat = list_ext(folder, '.mat');
info.mlx = list_ext(folder, '.mlx');
info.mlapp = list_ext(folder, '.mlapp');
info.p = list_ext(folder, '.p');
info.mlappinstall = list_ext(folder, '.mlappinstall');
info.mlpkginstall = list_ext(folder, '.mlpkginstall');
info.slx = list_ext(folder, '.slx');
info.mdl = list_ext(folder, '.mdl');
end

function names = list_ext(folder, ext)
d = dir(fullfile(folder, ['*' ext]));
names = {};
for k = 1:numel(d)
    if ~d(k).isdir
        names{end + 1} = d(k).name;
    end
end
names = sort(names);
end
