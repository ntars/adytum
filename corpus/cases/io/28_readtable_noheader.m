fid=fopen('/tmp/adytum_io_28.csv','w'); fprintf(fid,'10\n20\n30\n'); fclose(fid); T=readtable('/tmp/adytum_io_28.csv','ReadVariableNames',false); result=T.Var1';
