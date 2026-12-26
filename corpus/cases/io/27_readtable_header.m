fid=fopen('/tmp/adytum_io_27.csv','w'); fprintf(fid,'name,val\n'); fprintf(fid,'alice,10\n'); fprintf(fid,'bob,20\n'); fclose(fid); T=readtable('/tmp/adytum_io_27.csv'); result=[T.val'];
