function tf = islocalmin(x)
% ISLOCALMIN  Find local minima.
if isvector(x)
    v = x(:);
    n = numel(v);
    tf = false(n, 1);
    for i = 1:n
        if i == 1
            tf(i) = n > 1 && v(1) < v(2);
        elseif i == n
            tf(i) = v(n) < v(n - 1);
        else
            tf(i) = v(i) < v(i - 1) && v(i) < v(i + 1);
        end
    end
    if isrow(x), tf = tf.'; end
else
    tf = imregionalmin(x);
end
end
