// Run original fragment_index::alias_span::clip_at_range (0x10618d620).
#include <pthread.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/mman.h>
#include <unistd.h>

enum { CODE_SIZE = 76, FILE_OFFSET = 102290976 };
typedef bool (*clip_fn)(uint64_t, uint64_t, int64_t, uint64_t, uint64_t *);

static void observe(clip_fn clip, const char *name, uint64_t start, uint64_t first,
                    int64_t tag, uint64_t second, uint64_t initial,
                    bool expected_bool, uint64_t expected_len) {
    uint64_t length = initial;
    bool result = clip(start, first, tag, second, &length);
    printf("%s\tstart=%llu\tfirst=%llu\ttag=%lld\tsecond=%llu\tinitial=%llu"
           "\tresult=%u\tlength=%llu\n", name, (unsigned long long)start,
           (unsigned long long)first, (long long)tag, (unsigned long long)second,
           (unsigned long long)initial, result, (unsigned long long)length);
    if (result != expected_bool || length != expected_len) exit(1);
}

int main(int argc, char **argv) {
    if (argc != 2) return 2;
    FILE *f = fopen(argv[1], "rb");
    if (!f) { perror("fopen"); return 2; }
    size_t page_size = (size_t)sysconf(_SC_PAGESIZE);
    void *code = mmap(NULL, page_size, PROT_READ | PROT_WRITE | PROT_EXEC,
                      MAP_PRIVATE | MAP_ANON | MAP_JIT, -1, 0);
    if (code == MAP_FAILED) { perror("mmap"); return 2; }
    pthread_jit_write_protect_np(0);
    if (fseeko(f, FILE_OFFSET, SEEK_SET) != 0 || fread(code, 1, CODE_SIZE, f) != CODE_SIZE) {
        perror("read original code"); return 2;
    }
    __builtin___clear_cache(code, (char *)code + CODE_SIZE);
    pthread_jit_write_protect_np(1);
    fclose(f);
    clip_fn clip = (clip_fn)code;
    observe(clip, "first-clips", 10, 18, 1, 30, 20, false, 8);
    observe(clip, "first-preserves-shorter", 10, 18, 0, 30, 3, false, 3);
    observe(clip, "first-wins-over-tag", 10, 18, 9, 11, 20, false, 8);
    observe(clip, "not-finite-unbounded", 10, 10, 0, 30, 20, true, 20);
    observe(clip, "not-finite-other-tag", 10, 9, 2, 30, 20, true, 20);
    observe(clip, "finite-no-overlap", 10, 10, 1, 10, 20, false, 20);
    observe(clip, "finite-left-of-start", 10, 9, 1, 8, 20, false, 20);
    observe(clip, "finite-clips", 10, 10, 1, 14, 20, true, 4);
    observe(clip, "finite-preserves-shorter", 10, 9, 1, 14, 2, true, 2);
    observe(clip, "zero-length", 10, 18, 1, 30, 0, false, 0);
    return 0;
}
