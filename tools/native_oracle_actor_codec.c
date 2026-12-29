// Run original ActorId::encode_versioned with a preallocated Rust Vec layout.
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>

enum { CODE_SIZE = 808, FILE_OFFSET = 50074308 };
typedef struct { size_t cap; uint8_t *ptr; size_t len; } raw_vec;
typedef uint64_t (*encoder_fn)(const uint8_t *, raw_vec *);

static void check(encoder_fn encode, int tag, size_t payload_len, size_t prefix) {
    uint8_t input[24] = {0};
    uint8_t output[64] = {0};
    input[0] = (uint8_t)tag;
    for (size_t i = 0; i < payload_len; i++) input[i + 1] = (uint8_t)(0xa0 + i);
    for (size_t i = 0; i < prefix; i++) output[i] = 0x55;
    raw_vec vec = { .cap = sizeof(output), .ptr = output, .len = prefix };
    uint64_t status = encode(input, &vec);
    printf("tag=%d\tprefix=%zu\tstatus=%llu\tlength=%zu\tbytes=", tag, prefix,
           (unsigned long long)status, vec.len);
    for (size_t i = 0; i < vec.len; i++) printf("%02x", output[i]);
    putchar('\n');
    if (status != 0 || vec.len != prefix + 4 + payload_len ||
        output[prefix] != 0x92 || output[prefix+1] != tag ||
        output[prefix+2] != 0xc4 || output[prefix+3] != payload_len ||
        memcmp(output + prefix + 4, input + 1, payload_len) != 0) exit(1);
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
    check(encoder, 0, 20, 0);
    check(encoder, 1, 16, 0);
    check(encoder, 0, 20, 2);
    check(encoder, 1, 16, 2);
    return 0;
}
