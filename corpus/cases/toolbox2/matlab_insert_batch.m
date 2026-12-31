ok1 = strcmp(insertAfter('abcabc', 'b', 'X'), 'abXcabXc');
ok2 = strcmp(insertBefore('abcabc', 'b', 'Y'), 'aYbcaYbc');
ok3 = strcmp(insertAfter('abc', 'z', 'X'), 'abc');
result = double([ok1 ok2 ok3]);
