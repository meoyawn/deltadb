// Execute MapValues::get on non-panic, non-memcmp original-code paths.
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>

enum { CODE_SIZE = 356, FILE_OFFSET = 97853084, STRIDE = 64 };
typedef const uint8_t *(*get_fn)(const uint8_t *);

static void value(uint8_t *at, uint64_t counter, uint8_t tag) {
    memcpy(at, &counter, 8);
    at[8] = tag;
}

static void check(get_fn get, const char *scenario, int inline_form, int count,
                  uint64_t c0, uint64_t c1, uint64_t c2,
                  uint8_t t0, uint8_t t1, uint8_t t2, int expected) {
    uint8_t object[72] __attribute__((aligned(16))) = {0};
    uint8_t entries[3 * STRIDE] __attribute__((aligned(16))) = {0};
    size_t len = (size_t)count;
    uint8_t *start;
    if (inline_form) {
        memcpy(object + 0x40, &len, sizeof(len));
        start = object;
    } else {
        void *entry_ptr = entries;
        memcpy(object, &entry_ptr, sizeof(entry_ptr));
        memcpy(object + 8, &len, sizeof(len));
        size_t cap = 3;
        memcpy(object + 0x40, &cap, sizeof(size_t));
        start = entries;
    }
    value(start, c0, t0);
    if (count > 1) value(start + STRIDE, c1, t1);
    if (count > 2) value(start + 2 * STRIDE, c2, t2);
    const uint8_t *winner = get(object);
    intptr_t offset = winner - start;
    int index = (int)(offset / STRIDE);
    printf("scenario=%s\tinline=%d\tcount=%d\tc0=%llu\tc1=%llu\tc2=%llu\tt0=%u\tt1=%u\tt2=%u\tindex=%d\n",
           scenario, inline_form, count, (unsigned long long)c0, (unsigned long long)c1,
           (unsigned long long)c2, t0, t1, t2, index);
    if (offset < 0 || offset >= count * STRIDE || offset % STRIDE || index != expected) exit(1);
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
        perror("read code"); return 2;
    }
    __builtin___clear_cache(code, (char *)code + CODE_SIZE);
    pthread_jit_write_protect_np(1);
    fclose(f);
    get_fn get = (get_fn)code;
    check(get, "inline-single", 1, 1, 9, 0, 0, 1, 0, 0, 0);
    check(get, "heap-two-second", 0, 2, 1, 2, 0, 1, 1, 0, 1);
    check(get, "heap-two-first", 0, 2, 2, 1, 0, 1, 1, 0, 0);
    check(get, "heap-three-middle", 0, 3, 1, 3, 2, 1, 1, 1, 1);
    check(get, "heap-three-first", 0, 3, 3, 1, 2, 1, 1, 1, 0);
    check(get, "heap-tag-second", 0, 2, 7, 7, 0, 0, 1, 0, 1);
    check(get, "heap-tag-first", 0, 2, 7, 7, 0, 1, 0, 0, 0);
    return 0;
}
