d = gpuDevice();
result = [double(strcmp(d.Name, 'Adytum CPU fallback')), double(d.Simulated), d.AvailableMemory];
