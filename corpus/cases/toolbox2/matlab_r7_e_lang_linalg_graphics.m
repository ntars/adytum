% R7 E wave: sparse linalg, singular solve, scope, closures, classdef
% accessors/listeners, handle introspection and graphics handles.
A = sparse([1 0; 0 2]);
ok1 = norm(full(inv(A)) - [1 0; 0 0.5]) < 1e-12 && trace(A) == 3 && rank(A) == 2;
ok2 = abs(norm(A) - sqrt(5)) < 1e-12 && isequal(size(null(sparse([1 2; 2 4]))), [2 1]);
xsing = [1 2; 2 4] \ [1; 2];
ok3 = any(isnan(xsing)) || any(isinf(xsing));
ok4 = nargin(@r7fact) == 1 && nargout(@r7fact) == 1 && nargin('r7fact') == 1;
assignin('base', 'r7q', 9);
ok5 = exist('r7q', 'var') == 1 && r7q == 9;
r7_call_assign();
ok6 = exist('r7cy', 'var') == 1 && r7cy == 11;
hadd = r7_make_adder(10);
ok7 = hadd(5) == 15;
p = R7Prop(5);
ok8 = p.X == 50;
p.X = 7;
ok9 = p.X == 80;
dep = R7Dep();
ok10 = dep.X == 10;
dep.X = 7;
ok11 = dep.V == 8 && dep.X == 80;
hnd = R7Hnd(1);
ok12 = isa(hnd, 'handle') && strcmp(superclass(hnd), 'handle');
lst = R7Listener();
lh = addlistener(lst, 'Ping', @(src, evt) src.bump());
lst.fire();
c1 = lst.Count;
delete(lh);
lst.fire();
c2 = lst.Count;
ok13 = c1 == 1 && c2 == 1;
f = figure('Visible', 'off');
pl = plot([1 2 3], [4 5 6]);
ok14 = isequal(get(pl, 'XData'), [1 2 3]) && isequal(get(pl, 'YData'), [4 5 6]) && isstruct(get(pl));
hx = xlabel('Time');
hy = ylabel('Value');
xl = get(gca, 'XLabel');
ok15 = ishandle(hx) && ishandle(hy) && ishandle(xl) && strcmp(xl.String, 'Time');
found = findobj(f, 'Type', 'line');
ok16 = numel(found) >= 1;
hg = histogram([1 2 2 3]);
ok17 = strcmp(class(hg), 'Histogram') && isequal(get(hg, 'Counts'), [1 2 1]);
grid on;
box on;
ok18 = strcmp(get(gca, 'XGrid'), 'on') && strcmp(get(gca, 'Box'), 'on');
pl2 = plot(1:3);
tiledlayout(1, 2);
set(pl2, 'LineWidth', 2);
ok19 = true;
close(f);
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10 ok11 ok12 ok13 ok14 ok15 ok16 ok17 ok18 ok19]);

function r = r7fact(n)
  if n <= 1
    r = 1;
  else
    r = n * r7fact(n - 1);
  end
end

function r7_call_assign()
  evalin('caller', 'r7cy = 11;');
end

function h = r7_make_adder(k)
  function r = add(x)
    r = x + k;
  end
  h = @add;
end

classdef R7Prop
  properties
    X
  end
  methods
    function obj = R7Prop(x)
      obj.X = x;
    end
    function v = get.X(obj)
      v = obj.X * 10;
    end
    function set.X(obj, v)
      obj.X = v + 1;
    end
  end
end

classdef R7Dep
  properties
    V = 1;
  end
  properties (Dependent)
    X
  end
  methods
    function v = get.X(obj)
      v = obj.V * 10;
    end
    function set.X(obj, v)
      obj.V = v + 1;
    end
  end
end

classdef R7Hnd < handle
  properties
    X = 0;
  end
  methods
    function obj = R7Hnd(x)
      obj.X = x;
    end
    function bump(obj)
      obj.X = obj.X + 1;
    end
  end
end

classdef R7Listener < handle
  properties
    Count = 0;
  end
  events
    Ping
  end
  methods
    function fire(obj)
      notify(obj, 'Ping');
    end
    function bump(obj)
      obj.Count = obj.Count + 1;
    end
  end
end
