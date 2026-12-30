figure; plot([0 1], [0 1]);
fr = getframe(gcf);
c = double(fr.cdata);
result = [size(fr.cdata, 1), size(fr.cdata, 2), size(fr.cdata, 3), double(any(c(:) ~= 255)), double(isempty(fr.colormap)), double(strcmp(class(fr.cdata), 'uint8'))];
