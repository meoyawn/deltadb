// Path-limited FileTreeEntry::owner_entry: first active tombstone/later owner.
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>

enum { CODE_SIZE = 548, FILE_OFFSET = 6957304, RECORD = 0x58 };
typedef const void *(*owner_fn)(const void *);

static void put64(uint8_t *p, uint64_t n) { memcpy(p, &n, 8); }
static void observe(owner_fn fn, const char *name, int inline_form,
                    int first_active, int first_tombstone,
                    int second_active, int second_tombstone,
                    uint64_t first_counter, uint64_t second_counter,
                    int expected_index) {
    uint8_t entry[160] __attribute__((aligned(16))) = {0};
    uint8_t heap[2 * RECORD] __attribute__((aligned(16))) = {0};
    uint8_t *first = inline_form ? entry + 0x20 : heap;
    uint8_t *second = heap + RECORD;
    if (inline_form) {
        put64(entry + 0x18, 1);
    } else {
        put64(entry + 0x18, 2); // capacity > 1 selects heap branch
        put64(entry + 0x20, (uint64_t)(uintptr_t)heap);
        put64(entry + 0x28, 2);
    }
    first[0x50] = (uint8_t)first_active;
    first[0x10] = (uint8_t)(first_tombstone ? 2 : 0);
    second[0x50] = (uint8_t)second_active;
    second[0x10] = (uint8_t)(second_tombstone ? 2 : 0);
    put64(first, first_counter);
    put64(second, second_counter);
    const void *actual = fn(entry);
    int index = actual == NULL ? -1 : actual == first ? 0 : actual == second ? 1 : -2;
    printf("%s\tinline=%d\tfirst_active=%d\tfirst_tombstone=%d"
           "\tsecond_active=%d\tsecond_tombstone=%d\tfirst_counter=%llu"
           "\tsecond_counter=%llu\towner_index=%d\n",
           name, inline_form, first_active, first_tombstone,
           second_active, second_tombstone,
           (unsigned long long)first_counter, (unsigned long long)second_counter,
           index);
    if (index != expected_index) exit(1);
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
    owner_fn fn = (owner_fn)code;
    observe(fn, "inline-active-tombstone", 1, 1, 1, 0, 0, 0, 0, -1);
    observe(fn, "inline-inactive-tombstone", 1, 0, 1, 0, 0, 0, 0, -1);
    observe(fn, "heap-first-active-tombstone", 0, 1, 1, 1, 0, 0, 0, -1);
    observe(fn, "heap-first-inactive-second-live", 0, 0, 1, 1, 0, 0, 0, 1);
    observe(fn, "heap-first-inactive-second-tombstone", 0, 0, 1, 1, 1, 0, 0, -1);
    observe(fn, "live-higher-counter-than-tombstone", 0, 1, 0, 1, 1, 100, 50, 0);
    observe(fn, "tombstone-higher-counter-than-live", 0, 1, 0, 1, 1, 100, 200, -1);
    observe(fn, "equal-counter-tombstone-tag-wins", 0, 1, 0, 1, 1, 100, 100, -1);
    return 0;
}
