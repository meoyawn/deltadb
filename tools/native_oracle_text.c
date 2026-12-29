// Execute original DeltaDB normalized_offset at 0x10618cb04, unchanged bytes.
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <pthread.h>
#include <unistd.h>

enum { CODE_SIZE = 648, FILE_OFFSET = 102288132 };
typedef size_t (*normalized_fn)(const uint8_t *, size_t, size_t);

static void observe(normalized_fn fn, const char *name, const uint8_t *bytes,
                    size_t length, size_t requested, size_t expected) {
    size_t actual = fn(bytes, length, requested);
    printf("%s\t%zu\t%zu\t%zu\t%zu\t", name, length, requested, actual, expected);
    for (size_t i = 0; i < length; i++) printf("%02x", bytes[i]);
    putchar('\n');
    if (actual != expected) exit(1);
}

int main(int argc, char **argv) {
    if (argc != 2) { fprintf(stderr, "usage: %s delta-app\n", argv[0]); return 2; }
    FILE *original = fopen(argv[1], "rb");
    if (!original) { perror("fopen"); return 2; }
    size_t page_size = (size_t)sysconf(_SC_PAGESIZE);
    void *code = mmap(NULL, page_size, PROT_READ | PROT_WRITE | PROT_EXEC,
                      MAP_PRIVATE | MAP_ANON | MAP_JIT, -1, 0);
    if (code == MAP_FAILED) { perror("mmap MAP_JIT"); return 2; }
    pthread_jit_write_protect_np(0);
    if (fseeko(original, FILE_OFFSET, SEEK_SET) != 0 ||
        fread(code, 1, CODE_SIZE, original) != CODE_SIZE) {
        perror("read original code"); return 2;
    }
    fclose(original);
    __builtin___clear_cache(code, (char *)code + CODE_SIZE);
    pthread_jit_write_protect_np(1);
    normalized_fn fn = (normalized_fn)code;

    const uint8_t simple[] = {'a', '\r', '\n', 'b', '\r', '\n'};
    observe(fn, "simple", simple, 6, 0, 0);
    observe(fn, "simple", simple, 6, 1, 1);
    observe(fn, "simple", simple, 6, 2, 2);
    observe(fn, "simple", simple, 6, 3, 2);
    observe(fn, "simple", simple, 6, 4, 3);
    observe(fn, "simple", simple, 6, 5, 4);
    observe(fn, "simple", simple, 6, 6, 4);
    observe(fn, "past-end", simple, 6, 9, 7);
    const uint8_t isolated[] = {'x', '\r', 'X', '\n', '\r'};
    observe(fn, "isolated-cr", isolated, 5, 5, 5);

    uint8_t wide[128];
    memset(wide, 'a', sizeof(wide));
    const size_t positions[] = {15, 31, 63, 95, 126};
    for (size_t i = 0; i < sizeof(positions)/sizeof(positions[0]); i++) {
        wide[positions[i]] = '\r'; wide[positions[i] + 1] = '\n';
    }
    observe(fn, "simd-boundary", wide, 128, 16, 16);
    observe(fn, "simd-boundary", wide, 128, 17, 16);
    observe(fn, "simd-boundary", wide, 128, 64, 62);
    observe(fn, "simd-boundary", wide, 128, 65, 62);
    observe(fn, "simd-boundary", wide, 128, 128, 123);
    munmap(code, page_size);
    return 0;
}
