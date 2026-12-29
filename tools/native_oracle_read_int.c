// Execute original rmp::decode::read_int::<u64> on successful local paths.
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>

enum { CODE_SIZE = 636, FILE_OFFSET = 98171560 };
typedef struct { const uint8_t *ptr; size_t len; } input_slice;
typedef void (*read_fn)(uint8_t *, input_slice *);

static void check(read_fn read_int, const char *scenario, const uint8_t *bytes,
                  size_t len, size_t consumed, uint64_t expected) {
    uint8_t result[16] = {0};
    input_slice input = { .ptr = bytes, .len = len };
    read_int(result, &input);
    uint64_t value;
    memcpy(&value, result + 8, sizeof(value));
    printf("scenario=%s\tinput=", scenario);
    for (size_t i = 0; i < len; i++) printf("%02x", bytes[i]);
    printf("\ttag=%u\tvalue=%llu\tconsumed=%zu\tremaining=%zu\n",
           result[0], (unsigned long long)value, (size_t)(input.ptr - bytes), input.len);
    if (result[0] != 0xff || value != expected ||
        input.ptr != bytes + consumed || input.len != len - consumed) exit(1);
}

#define CHECK(scenario, consumed, value, ...) do { \
    const uint8_t input[] = {__VA_ARGS__}; \
    check(read_int, scenario, input, sizeof(input), consumed, value); \
} while (0)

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
    read_fn read_int = (read_fn)code;
    CHECK("positive-fixint", 1, 127, 0x7f,0x42);
    CHECK("uint8", 2, 255, 0xcc,0xff,0x42);
    CHECK("uint16", 3, 256, 0xcd,0x01,0x00,0x42);
    CHECK("uint32", 5, 65536, 0xce,0x00,0x01,0x00,0x00,0x42);
    CHECK("uint64-max", 9, UINT64_MAX, 0xcf,0xff,0xff,0xff,0xff,0xff,0xff,0xff,0xff,0x42);
    CHECK("int8-zero", 2, 0, 0xd0,0x00,0x42);
    CHECK("int8-max", 2, 127, 0xd0,0x7f,0x42);
    CHECK("int16", 3, 256, 0xd1,0x01,0x00,0x42);
    CHECK("int32", 5, 65536, 0xd2,0x00,0x01,0x00,0x00,0x42);
    CHECK("int64", 9, 4294967296ULL, 0xd3,0x00,0x00,0x00,0x01,0x00,0x00,0x00,0x00,0x42);
    CHECK("int64-max", 9, INT64_MAX, 0xd3,0x7f,0xff,0xff,0xff,0xff,0xff,0xff,0xff,0x42);
    return 0;
}
