a=gpuArray([1 2 3]); b=gather(a); result=[b, double(strcmp(class(a),'double'))];
