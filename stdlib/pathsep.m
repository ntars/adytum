function s = pathsep()
% PATHSEP  Path separator for this platform (';' on Windows, ':' elsewhere).
if ispc()
    s = ';';
else
    s = ':';
end
end
