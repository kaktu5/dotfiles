/* based on https://github.com/galtrhan/unity-fix */

#define _GNU_SOURCE

#include <dlfcn.h>
#include <fcntl.h>
#include <stdarg.h>
#include <stdio.h>
#include <string.h>
#include <sys/types.h>
#include <unistd.h>

static _Thread_local FILE* opened_proc_file = NULL;

static void
patch(void* buf, size_t len)
{
  static const char target[] = "/proc/self/exe";
  static const char fake[] = "/var/empty/nah";
  _Static_assert(sizeof target == sizeof fake, "length mismatch");

  if (len >= sizeof target - 1 && memcmp(buf, target, sizeof target - 1) == 0)
    memcpy(buf, fake, sizeof fake - 1);
}

#define DEFINE_FOPEN(name)                                                                                             \
  FILE* name(const char* pathname, const char* mode)                                                                   \
  {                                                                                                                    \
    static FILE* (*real_fn)(const char*, const char*) = NULL;                                                          \
    if (!real_fn)                                                                                                      \
      real_fn = dlsym(RTLD_NEXT, #name);                                                                               \
    opened_proc_file = NULL;                                                                                           \
    FILE* ret = real_fn(pathname, mode);                                                                               \
    if (ret && strncmp(pathname, "/proc/", 6) == 0)                                                                    \
      opened_proc_file = ret;                                                                                          \
    return ret;                                                                                                        \
  }

DEFINE_FOPEN(fopen)
DEFINE_FOPEN(fopen64)

size_t
fread(void* ptr, size_t size, size_t nmemb, FILE* stream)
{
  static size_t (*real_fread)(void*, size_t, size_t, FILE*) = NULL;
  if (!real_fread)
    real_fread = dlsym(RTLD_NEXT, "fread");

  size_t ret = real_fread(ptr, size, nmemb, stream);
  if (stream == opened_proc_file)
    patch(ptr, ret * size);
  return ret;
}

static _Thread_local int opened_proc_fd = -1;

#define DEFINE_OPEN(name)                                                                                              \
  int name(const char* pathname, int flags, ...)                                                                       \
  {                                                                                                                    \
    static int (*real_fn)(const char*, int, ...) = NULL;                                                               \
    if (!real_fn)                                                                                                      \
      real_fn = dlsym(RTLD_NEXT, #name);                                                                               \
    mode_t mode = 0;                                                                                                   \
    int has_mode = 0;                                                                                                  \
    if (flags & O_CREAT) {                                                                                             \
      va_list ap;                                                                                                      \
      va_start(ap, flags);                                                                                             \
      mode = va_arg(ap, mode_t);                                                                                       \
      va_end(ap);                                                                                                      \
      has_mode = 1;                                                                                                    \
    }                                                                                                                  \
    int fd = has_mode ? real_fn(pathname, flags, mode) : ((int (*)(const char*, int))real_fn)(pathname, flags);        \
    if (fd >= 0 && strncmp(pathname, "/proc/", 6) == 0)                                                                \
      opened_proc_fd = fd;                                                                                             \
    return fd;                                                                                                         \
  }

DEFINE_OPEN(open)
DEFINE_OPEN(open64)

ssize_t
read(int fd, void* buf, size_t count)
{
  static ssize_t (*real_read)(int, void*, size_t) = NULL;
  if (!real_read)
    real_read = dlsym(RTLD_NEXT, "read");

  ssize_t ret = real_read(fd, buf, count);
  if (ret > 0 && fd == opened_proc_fd)
    patch(buf, ret);
  return ret;
}

int
close(int fd)
{
  static int (*real_close)(int) = NULL;
  if (!real_close)
    real_close = dlsym(RTLD_NEXT, "close");

  if (fd == opened_proc_fd)
    opened_proc_fd = -1;

  return real_close(fd);
}
