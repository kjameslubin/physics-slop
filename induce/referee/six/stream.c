#include <stdio.h>

// One lowercase record, with or without its final newline.
static size_t collapse(unsigned char *s, size_t n) {
    size_t used = 0;
    for (size_t i = 0; i < n; ++i)
        if (!used || s[i] != s[used - 1])
            s[used++] = s[i];
    return used;
}

static void accumulate(unsigned char *s, size_t n) {
    int state = 0;
    for (size_t i = 0; i < n; ++i) {
        state = (state + s[i] - 'a') % 26;
        s[i] = (unsigned char)('a' + state);
    }
}

enum { A, B, AB, BA };
int main(int argc, char **argv) {
    (void)argv;
    if (argc != 1) return 2;
    unsigned char s[65537];
    size_t n = fread(s, 1, sizeof s, stdin);
    if (n == sizeof s || ferror(stdin)) return 2;
    if (n && s[n - 1] == '\n') --n;
    for (size_t i = 0; i < n; ++i)
        if (s[i] < 'a' || s[i] > 'z') return 2;

    if (TASK == A || TASK == AB) n = collapse(s, n);
    if (TASK != A) accumulate(s, n);
    if (TASK == BA) n = collapse(s, n);
    fwrite(s, 1, n, stdout);
    putchar('\n');
    return ferror(stdout) ? 1 : 0;
}
