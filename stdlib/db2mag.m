function m = db2mag(db)
% DB2MAG  Convert decibels to magnitude.
m = 10.^(db / 20);
end
