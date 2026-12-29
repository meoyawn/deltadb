// Path-limited original-code oracle: HistoryDeltaBatch::causal_parent no-match.
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>

enum { CODE_SIZE = 376, FILE_OFFSET = 98005612 };
typedef struct { uint64_t tag; const void *ptr; uint64_t unused; } parent_result;
typedef parent_result (*parent_fn)(const void *);

static void run(parent_fn fn, const char *name, size_t count) {
    uint8_t batch[128] __attribute__((aligned(16))) = {0};
    uint8_t events[2 * 0x110] __attribute__((aligned(16))) = {0};
    uint64_t negative_tag = UINT64_C(0x8000000000000000);
    memcpy(events, &negative_tag, 8);
    memcpy(events + 0x110, &negative_tag, 8);
    void *events_ptr = events;
    memcpy(batch + 8, &events_ptr, 8);
    memcpy(batch + 16, &count, 8);
    parent_result actual = fn(batch);
    int borrowed_base = actual.ptr == batch + 0x38;
    printf("%s\tcount=%zu\tresult_tag=%llu\tborrowed_base=%d\n", name,
           count, (unsigned long long)actual.tag, borrowed_base);
    if (actual.tag != 0 || !borrowed_base) exit(1);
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
    parent_fn fn = (parent_fn)code;
    run(fn, "empty-events", 0);
    run(fn, "one-negative-tag", 1);
    run(fn, "two-negative-tags", 2);
    return 0;
}
