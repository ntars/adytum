classdef implay < handle
%IMPLAY Headless image-sequence player handle with step/play/close semantics.
%   H = IMPLAY(FRAMES) or IMPLAY(FRAMES, FPS) accepts an HxWx3xT RGB stack,
%   an HxWxT grayscale stack, a single HxW image, or a cell array of frames.
%   No window is created in this headless runtime; frames are accessed via H.

    properties
        Frames = {}
        CurrentFrame = 1
        FrameCount = 0
        FrameRate = 30
        IsOpen = true
    end
    methods
        function obj = implay(frames, fps)
            if nargin < 1 || nargin > 2
                error('Adytum:InvalidArgument', 'implay requires frames and an optional fps');
            end
            if nargin == 2
                if ~isnumeric(fps) || ~isscalar(fps) || ~isfinite(double(fps)) || double(fps) <= 0
                    error('Adytum:InvalidArgument', 'implay fps must be a positive finite scalar');
                end
                obj.FrameRate = double(fps);
            end
            obj.Frames = implay_pack_frames(frames);
            obj.FrameCount = numel(obj.Frames);
            obj.CurrentFrame = 1;
            obj.IsOpen = true;
        end

        function frame = step(obj)
            %STEP Return the current frame and advance the play cursor.
            if ~obj.IsOpen || obj.CurrentFrame < 1 || obj.CurrentFrame > obj.FrameCount
                frame = [];
                return;
            end
            frame = obj.Frames{obj.CurrentFrame};
            obj.CurrentFrame = obj.CurrentFrame + 1;
        end

        function count = play(obj)
            %PLAY Consume remaining frames headlessly; returns count played.
            count = 0;
            if ~obj.IsOpen
                return;
            end
            while obj.CurrentFrame <= obj.FrameCount
                f = obj.step();
                if isempty(f)
                    break;
                end
                count = count + 1;
            end
        end

        function close(obj)
            %CLOSE Mark the player closed; subsequent step/play return empty.
            obj.IsOpen = false;
        end
    end
end
