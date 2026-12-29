// Execute original InodeLocation::cmp on paths avoiding external memcmp.
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>

enum { CODE_SIZE = 312, FILE_OFFSET = 96877736 };
typedef int32_t (*compare_fn)(const uint8_t *, const uint8_t *);

static void check(compare_fn compare, const char *scenario, int left_present, int right_present,
                  uint64_t left_rank, uint64_t right_rank, uint64_t left_delta,
                  uint64_t right_delta, uint8_t left_actor, uint8_t right_actor,
                  int32_t expected) {
    uint8_t left[96] = {0}, right[96] = {0};
    left[8] = left_present ? 1 : 2;
    right[8] = right_present ? 1 : 2;
    memcpy(left + 0x58, &left_rank, 8);
    memcpy(right + 0x58, &right_rank, 8);
    memcpy(left + 0x28, &left_delta, 8);
    memcpy(right + 0x28, &right_delta, 8);
    left[0x30] = left_actor;
    right[0x30] = right_actor;
    int32_t actual = compare(left, right);
    printf("scenario=%s\tleft_present=%d\tright_present=%d\tleft_rank=%llu\tright_rank=%llu\tleft_delta=%llu\tright_delta=%llu\tleft_actor=%u\tright_actor=%u\tactual=%d\n",
           scenario, left_present, right_present,
           (unsigned long long)left_rank, (unsigned long long)right_rank,
           (unsigned long long)left_delta, (unsigned long long)right_delta,
           left_actor, right_actor, actual);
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
    check(compare, "absent-left", 0, 1, 100, 0, 0, 0, 0, 0, -1);
    check(compare, "absent-right", 1, 0, 0, 100, 0, 0, 0, 0, 1);
    check(compare, "both-absent-rank-ignored", 0, 0, 100, 1, 0, 0, 0, 0, 0);
    check(compare, "rank-left-lower", 1, 1, 5, 9, 0, 0, 0, 0, -1);
    check(compare, "rank-left-higher", 1, 1, 9, 5, 0, 0, 0, 0, 1);
    check(compare, "delta-left-lower", 1, 1, 7, 7, 1, 2, 1, 1, -1);
    check(compare, "delta-left-higher", 1, 1, 7, 7, 2, 1, 1, 1, 1);
    check(compare, "actor-tag-left-lower", 1, 1, 7, 7, 3, 3, 0, 1, -1);
    return 0;
}
