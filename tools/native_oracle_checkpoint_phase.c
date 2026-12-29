// Run original CheckpointPublicationPhase::from_sql for valid scalar phases.
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/mman.h>
#include <unistd.h>

enum { CODE_SIZE = 296, FILE_OFFSET = 103770444 };
typedef struct { uint8_t bytes[24]; } phase_result;
typedef phase_result (*phase_fn)(int64_t);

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
    phase_fn decode = (phase_fn)code;
    for (int64_t value = 0; value <= 5; value++) {
        phase_result result = decode(value);
        printf("input=%lld\tresult_tag=%u\tphase=%u\n", (long long)value,
               result.bytes[0], result.bytes[1]);
        if (result.bytes[0] != 0 || result.bytes[1] != value) return 1;
    }
    return 0;
}
