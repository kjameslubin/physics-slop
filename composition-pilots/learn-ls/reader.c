/* One unfiltered record per call. The caller owns the directory stream. */
#include <dirent.h>
#include <errno.h>
#include <string.h>
#include <stdint.h>
#include <sys/stat.h>
#include <fcntl.h>

void *start_dir(const char *path) { return opendir(path); }
int end_dir(void *handle) { return closedir((DIR *)handle); }
int record(void *handle, char *name, size_t n, int64_t *out) {
    DIR *dir = (DIR *)handle;
    errno = 0;
    struct dirent *item = readdir(dir);
    if (item == NULL) return errno == 0 ? 0 : -1;
    size_t len = strlen(item->d_name);
    if (len >= n) {errno = ERANGE; return -1;}
    memcpy(name, item->d_name, len+1);
    struct stat st;
    if (fstatat(dirfd(dir), name, &st, AT_SYMLINK_NOFOLLOW)) return -1;
    out[0] = st.st_size;
    out[1] = st.st_mode & S_IFMT;
    out[2] = len;
    out[3] = (int64_t)st.st_ino;
    return 1;
}
