// Execute the original Uuid::encode_versioned leaf on a Vec with spare capacity.
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>

enum { CODE_SIZE = 268, FILE_OFFSET = 98580092 };
typedef struct { size_t cap; uint8_t *ptr; size_t len; } raw_vec;
typedef uint64_t (*encoder_fn)(const uint8_t *, raw_vec *);

static void check(encoder_fn encode, const char *scenario, uint8_t seed, size_t prefix) {
    uint8_t input[16], output[64] = {0};
    for (size_t i = 0; i < sizeof(input); i++) input[i] = (uint8_t)(seed + i);
    for (size_t i = 0; i < prefix; i++) output[i] = 0x55;
    raw_vec vec = { .cap = sizeof(output), .ptr = output, .len = prefix };
    uint64_t status = encode(input, &vec);
    printf("scenario=%s\tseed=%u\tprefix=%zu\tstatus=%llu\tlength=%zu\tbytes=",
           scenario, seed, prefix, (unsigned long long)status, vec.len);
    for (size_t i = 0; i < vec.len; i++) printf("%02x", output[i]);
    putchar('\n');
    if (status != 0 || vec.len != prefix + 18 || output[prefix] != 0xc4 ||
        output[prefix+1] != 0x10 || memcmp(output + prefix + 2, input, 16) != 0) exit(1);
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
    encoder_fn encoder = (encoder_fn)code;
    check(encoder, "ascending-empty", 0x00, 0);
    check(encoder, "ascending-prefixed", 0xa0, 2);
    check(encoder, "wraparound", 0xf8, 4);
    check(encoder, "exact-capacity", 0x80, 46);
    return 0;
}
