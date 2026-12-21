sp = sparse([1 0 0; 0 0 2]);
result = [size(sp,1), size(sp,2), numel(sp), nnz(sp)];
