// Original DeltaId slice ordering, restricted to non-memcmp branches.
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>

enum { CODE_SIZE = 200, FILE_OFFSET = 9512088 };
typedef int32_t (*compare_fn)(const uint8_t *, size_t, const uint8_t *, size_t);

static void check(compare_fn compare, const char *scenario, size_t left_len, size_t right_len,
                  uint64_t left_counter, uint64_t right_counter,
                  uint8_t left_tag, uint8_t right_tag, int32_t expected) {
    uint8_t left[32] = {0}, right[32] = {0};
    memcpy(left, &left_counter, 8);
    memcpy(right, &right_counter, 8);
    left[8] = left_tag;
    right[8] = right_tag;
    int32_t actual = compare(left, left_len, right, right_len);
    printf("scenario=%s\tleft_len=%zu\tright_len=%zu\tleft_counter=%llu\tright_counter=%llu\tleft_tag=%u\tright_tag=%u\tactual=%d\n",
           scenario, left_len, right_len,
           (unsigned long long)left_counter, (unsigned long long)right_counter,
           left_tag, right_tag, actual);
    if (actual != expected) exit(1);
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
    compare_fn compare = (compare_fn)code;
    check(compare, "empty-left", 0, 1, 0, 0, 0, 0, -1);
    check(compare, "empty-right", 1, 0, 0, 0, 0, 0, 1);
    check(compare, "counter-left-less", 1, 1, 1, 2, 0, 0, -1);
    check(compare, "counter-left-greater", 1, 1, 2, 1, 0, 0, 1);
    check(compare, "counter-max", 1, 1, UINT64_MAX, 0, 0, 0, 1);
    check(compare, "actor-tag-left-less", 1, 1, 7, 7, 0, 1, -1);
    check(compare, "actor-tag-left-greater", 1, 1, 7, 7, 1, 0, 1);
    return 0;
}
