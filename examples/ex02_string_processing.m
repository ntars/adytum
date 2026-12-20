% String processing: split, uppercase, join, count.
sentence = 'the quick brown fox';
words = strsplit(sentence, ' ');
upper_words = cellfun(@upper, words, 'UniformOutput', false);
joined = strjoin(upper_words, '-');
result = [joined ':' num2str(numel(words))];
