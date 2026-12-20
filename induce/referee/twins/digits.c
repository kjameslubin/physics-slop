#include <stdio.h>

// Accept the same single-record interface as the letter teachers.
enum { AB, BA };
int main(int argc, char **argv) {
    (void)argv;
    if (argc != 1) return 2;
    unsigned char line[65537];
    size_t n = fread(line, 1, sizeof line, stdin);
    if (n == sizeof line || ferror(stdin)) return 2;
    if (n && line[n - 1] == '\n') --n;
    for (size_t i = 0; i < n; ++i)
        if (line[i] < '0' || line[i] > '9') return 2;

    int sum = 0, previous = -1;
    for (size_t i = 0; i < n; ++i) {
        int digit = line[i] - '0';
        if (ORDER == AB && digit == previous) continue;
        sum = (sum + digit) % 10;
        if (ORDER == BA && sum == previous) continue;
        putchar('0' + sum);
        previous = ORDER == AB ? digit : sum;
    }
    putchar('\n');
    return ferror(stdout) ? 1 : 0;
}
