G = hadamard(4);
result = [G(:)', max(max(abs(G * G' - 4 * eye(4))))];
