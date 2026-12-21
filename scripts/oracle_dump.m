function d = oracle_dump(v)
% Serialize an Octave value into a JSON-friendly dump that mirrors the
% Adytum-side dump format (kind + column-major payload). Numeric vectors are
% wrapped in cell arrays so jsonencode always emits JSON arrays (a 1-element
% vector would otherwise collapse into a bare number).
  if iscell(v)
    n = numel(v);
    els = cell(1, n);
    for k = 1:n
      els{k} = oracle_dump(v{k});
    end
    d = struct('kind', 'cell', 'elements', {els});
  elseif isstruct(v)
    fn = fieldnames(v);
    data = cell(1, numel(v) * numel(fn));
    idx = 1;
    for e = 1:numel(v)
      for f = 1:numel(fn)
        data{idx} = oracle_dump(v(e).(fn{f}));
        idx = idx + 1;
      end
    end
    d = struct('kind', 'struct', 'fields', {fn}, 'data', {data});
  elseif islogical(v)
    d = struct('kind', 'logical', 'bits', {num2cell(double(v(:))')});
  elseif ischar(v)
    d = struct('kind', 'char', 'units', {num2cell(double(v(:))')});
  elseif isnumeric(v)
    if issparse(v)
      v = full(v);
    end
    if iscomplex(v)
      d = struct('kind', 'complex', 're', {json_nums(real(v(:))')}, ...
                 'im', {json_nums(imag(v(:))')});
    else
      d = struct('kind', 'numeric', 're', {json_nums(double(v(:))')}, ...
                 'im', {json_nums(zeros(1, numel(v)))});
    end
  else
    d = struct('kind', 'other');
  end
end

function c = json_nums(x)
% Converts a numeric vector to a cell where non-finite values are encoded as
% strings (JSON has no NaN/Inf).
  c = cell(1, numel(x));
  for k = 1:numel(x)
    if isnan(x(k))
      c{k} = 'NaN';
    elseif isinf(x(k))
      if x(k) > 0
        c{k} = 'Inf';
      else
        c{k} = '-Inf';
      end
    else
      c{k} = double(x(k));
    end
  end
end
