function d = tempdir()
% TEMPDIR  Temporary directory path (TMPDIR or /tmp), with trailing separator.
d = getenv('TMPDIR');
if isempty(d)
    d = '/tmp';
end
if d(end) ~= filesep
    d = [d filesep];
end
end
