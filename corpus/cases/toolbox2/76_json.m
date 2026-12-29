j = jsonencode([1 2 3]); d = jsondecode(j); result = [sum(d), numel(d)];
