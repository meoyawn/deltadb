// Path-limited original-code oracle: Clock::next/observe, uncontended lock only.
#include <inttypes.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>

typedef struct { uint8_t bytes[32]; } delta_id;
typedef delta_id (*next_fn)(const void *);
typedef delta_id (*reserve_fn)(const void *, size_t);
typedef void (*observe_fn)(const void *, const uint64_t *);

static void *load(FILE *f, long offset, size_t size) {
    size_t page_size = (size_t)sysconf(_SC_PAGESIZE);
    void *page = mmap(NULL, page_size, PROT_READ | PROT_WRITE | PROT_EXEC,
                      MAP_ANON | MAP_PRIVATE | MAP_JIT, -1, 0);
    if (page == MAP_FAILED) { perror("mmap"); exit(2); }
    pthread_jit_write_protect_np(0);
    if (fseeko(f, offset, SEEK_SET) != 0 || fread(page, 1, size, f) != size) {
        perror("read original code"); exit(2);
    }
    __builtin___clear_cache(page, (char *)page + size);
    pthread_jit_write_protect_np(1);
    return page;
}

static uint64_t at(const uint8_t *p) { uint64_t v; memcpy(&v, p, 8); return v; }
static void put(uint8_t *p, uint64_t v) { memcpy(p, &v, 8); }

int main(int argc, char **argv) {
    if (argc != 2) return 2;
    FILE *f = fopen(argv[1], "rb");
    if (!f) { perror("fopen"); return 2; }
    next_fn next = (next_fn)load(f, 103404924, 144);
    observe_fn observe = (observe_fn)load(f, 103405068, 164);
    reserve_fn reserve = (reserve_fn)load(f, 103405232, 220);
    fclose(f);

    uint8_t state[64] __attribute__((aligned(16))) = {0};
    void *state_pointer = state;
    // x0 -> Arc-like pointer; lock at state+16, DeltaId at state+24.
    put(state + 24, 41);
    state[32] = 1; state[33] = 0x42;
    delta_id returned = next(&state_pointer);
    printf("next\treturned=%" PRIu64 "\tstate=%" PRIu64 "\tlock=%u\tactor_tag=%u\tactor_0=%u\n",
           at(returned.bytes), at(state + 24), state[16], returned.bytes[8], returned.bytes[9]);
    if (at(returned.bytes) != 41 || at(state + 24) != 42 || state[16] != 0 ||
        returned.bytes[8] != 1 || returned.bytes[9] != 0x42) return 1;

    uint64_t older = 9;
    observe(&state_pointer, &older);
    printf("observe-older\tinput=%" PRIu64 "\tstate=%" PRIu64 "\tlock=%u\n",
           older, at(state + 24), state[16]);
    if (at(state + 24) != 42 || state[16] != 0) return 1;

    uint64_t equal = 42;
    observe(&state_pointer, &equal);
    printf("observe-equal\tinput=%" PRIu64 "\tstate=%" PRIu64 "\tlock=%u\n",
           equal, at(state + 24), state[16]);
    if (at(state + 24) != 43 || state[16] != 0) return 1;

    uint64_t newer = 100;
    observe(&state_pointer, &newer);
    printf("observe-newer\tinput=%" PRIu64 "\tstate=%" PRIu64 "\tlock=%u\n",
           newer, at(state + 24), state[16]);
    if (at(state + 24) != 101 || state[16] != 0) return 1;

    for (size_t count = 1; count <= 3; count++) {
        put(state + 24, 41);
        delta_id last = reserve(&state_pointer, count);
        printf("reserve\tcount=%zu\treturned=%" PRIu64 "\tstate=%" PRIu64
               "\tlock=%u\tactor_tag=%u\n", count, at(last.bytes),
               at(state + 24), state[16], last.bytes[8]);
        if (at(last.bytes) != 40 + count || at(state + 24) != 41 + count ||
            state[16] != 0 || last.bytes[8] != 1) return 1;
    }
    put(state + 24, UINT64_MAX);
    returned = next(&state_pointer);
    printf("next-wrap\tinitial=%" PRIu64 "\treturned=%" PRIu64 "\tstate=%" PRIu64 "\tlock=%u\n",
           UINT64_MAX, at(returned.bytes), at(state + 24), state[16]);
    if (at(returned.bytes) != UINT64_MAX || at(state + 24) != 0 || state[16] != 0) return 1;

    put(state + 24, 41);
    uint64_t max_observed = UINT64_MAX;
    observe(&state_pointer, &max_observed);
    printf("observe-wrap\tinitial=41\tinput=%" PRIu64 "\tstate=%" PRIu64 "\tlock=%u\n",
           max_observed, at(state + 24), state[16]);
    if (at(state + 24) != 0 || state[16] != 0) return 1;

    put(state + 24, UINT64_MAX);
    delta_id wrap_last = reserve(&state_pointer, 2);
    printf("reserve-wrap\tinitial=%" PRIu64 "\tcount=2\treturned=%" PRIu64
           "\tstate=%" PRIu64 "\tlock=%u\n",
           UINT64_MAX, at(wrap_last.bytes), at(state + 24), state[16]);
    if (at(wrap_last.bytes) != 0 || at(state + 24) != 1 || state[16] != 0) return 1;
    return 0;
}
