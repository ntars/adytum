function frames = implay_pack_frames(src)
%IMPLAY_PACK_FRAMES Normalize an image sequence into a bounded cell of frames.
%   Used by implay to validate HxWx3xT, HxWxT, HxW and cell-array inputs.

    max_frames = 4096;
    max_side = 4096;
    max_pixels = 64 * 1024 * 1024;
    if iscell(src)
        n = numel(src);
        if n < 1 || n > max_frames
            error('Adytum:InvalidArgument', 'implay frame count must be between 1 and 4096');
        end
        frames = cell(1, n);
        for k = 1:n
            f = src{k};
            if (~isnumeric(f) && ~islogical(f)) || numel(size(f)) > 3
                error('Adytum:InvalidArgument', 'implay cell elements must be numeric 2-D or 3-D arrays');
            end
            fs = size(f);
            if fs(1) < 1 || fs(2) < 1 || fs(1) > max_side || fs(2) > max_side || numel(f) > max_pixels
                error('Adytum:InvalidArgument', 'implay frame dimensions exceed the supported bounds');
            end
            frames{k} = f;
        end
        return;
    end
    if ~isnumeric(src) && ~islogical(src)
        error('Adytum:InvalidArgument', 'implay expects a numeric image sequence or cell array');
    end
    sz = size(src);
    nd = numel(sz);
    if nd < 2 || nd > 4
        error('Adytum:InvalidArgument', 'implay expects HxW, HxWxT or HxWx3xT data');
    end
    h = sz(1);
    w = sz(2);
    if nd == 4
        if sz(3) ~= 3
            error('Adytum:InvalidArgument', 'implay 4-D input must have 3 color channels');
        end
        t = sz(4);
    elseif nd == 3
        t = sz(3);
    else
        t = 1;
    end
    if t < 1 || t > max_frames || h < 1 || w < 1 || h > max_side || w > max_side ...
            || numel(src) > max_pixels
        error('Adytum:InvalidArgument', 'implay input exceeds the supported frame or pixel bounds');
    end
    frames = cell(1, t);
    for k = 1:t
        if nd == 4
            frames{k} = src(:,:,:,k);
        elseif nd == 3
            frames{k} = src(:,:,k);
        else
            frames{k} = src;
        end
    end
end
