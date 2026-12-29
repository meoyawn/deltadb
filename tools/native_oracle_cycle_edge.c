// Execute CycleEdge::cmp only on early branches that cannot reach memcmp.
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>

enum { CODE_SIZE = 416, FILE_OFFSET = 96881656 };
typedef int32_t (*cmp_fn)(const uint8_t *, const uint8_t *);

static void check(cmp_fn cmp, const char *scenario, uint64_t left_rank, uint64_t right_rank,
                  uint64_t left_counter, uint64_t right_counter,
                  uint8_t left_tag, uint8_t right_tag, int32_t expected) {
    uint8_t left[200] = {0}, right[200] = {0};
    memcpy(left + 0xc0, &left_rank, 8);
    memcpy(right + 0xc0, &right_rank, 8);
    memcpy(left, &left_counter, 8);
    memcpy(right, &right_counter, 8);
    left[8] = left_tag;
    right[8] = right_tag;
    int32_t actual = cmp(left, right);
    printf("scenario=%s\tleft_rank=%llu\tright_rank=%llu\tleft_counter=%llu\tright_counter=%llu\tleft_tag=%u\tright_tag=%u\tactual=%d\n",
           scenario, (unsigned long long)left_rank, (unsigned long long)right_rank,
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
    cmp_fn cmp = (cmp_fn)code;
    check(cmp, "rank-left-lower", 1, 2, 0, 0, 0, 0, -1);
    check(cmp, "rank-left-higher", 2, 1, 0, 0, 0, 0, 1);
    check(cmp, "rank-max", UINT64_MAX, 0, 0, 0, 0, 0, 1);
    check(cmp, "first-counter-left-lower", 7, 7, 1, 2, 0, 0, 1);
    check(cmp, "first-counter-left-higher", 7, 7, 2, 1, 0, 0, -1);
    check(cmp, "first-tag-left-lower", 7, 7, 3, 3, 0, 1, 1);
    check(cmp, "first-tag-left-higher", 7, 7, 3, 3, 1, 0, -1);
    return 0;
}
