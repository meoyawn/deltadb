// Runs two original, self-contained DeltaDB arm64 functions copied byte for byte
// from the SHA-256-pinned delta-app Mach-O. See analysis/design/oracle/REPORT.md.
#include <errno.h>
#include <inttypes.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>
#include <pthread.h>

struct subject {
    const char *name;
    uint64_t file_offset;
    size_t code_size;
};

static const struct subject ACTOR = {"ActorId::eq", 20719132, 104};
static const struct subject DELTA = {"DeltaId::eq", 102293416, 120};

typedef bool (*eq_fn)(const uint8_t *, const uint8_t *);

static eq_fn load_function(FILE *file, struct subject item, void **allocation) {
    long page_size = sysconf(_SC_PAGESIZE);
    if (page_size <= 0) { perror("sysconf"); exit(2); }
    void *page = mmap(NULL, (size_t)page_size, PROT_READ | PROT_WRITE | PROT_EXEC,
                      MAP_PRIVATE | MAP_ANON | MAP_JIT, -1, 0);
    if (page == MAP_FAILED) { perror("mmap executable memory"); exit(2); }
    pthread_jit_write_protect_np(0);
    if (fseeko(file, (off_t)item.file_offset, SEEK_SET) != 0 ||
        fread(page, 1, item.code_size, file) != item.code_size) {
        perror("read source Mach-O bytes"); exit(2);
    }
    __builtin___clear_cache((char *)page, (char *)page + item.code_size);
    pthread_jit_write_protect_np(1);
    *allocation = page;
    return (eq_fn)page;
}

static void run(eq_fn fn, const char *subject, const char *scenario,
                const uint8_t *left, const uint8_t *right, bool expected) {
    bool actual = fn(left, right);
    size_t input_size = strcmp(subject, ACTOR.name) == 0 ? 21 : 29;
    printf("%s\t%s\t%d\t%d\t", subject, scenario, actual, expected);
    for (size_t i = 0; i < input_size; i++) printf("%02x", left[i]);
    putchar('\t');
    for (size_t i = 0; i < input_size; i++) printf("%02x", right[i]);
    putchar('\n');
    if (actual != expected) exit(1);
}

int main(int argc, char **argv) {
    if (argc != 2) { fprintf(stderr, "usage: %s original-delta-app\n", argv[0]); return 2; }
    FILE *file = fopen(argv[1], "rb");
    if (!file) { perror("open source Mach-O"); return 2; }
    void *actor_page, *delta_page;
    eq_fn actor_eq = load_function(file, ACTOR, &actor_page);
    eq_fn delta_eq = load_function(file, DELTA, &delta_page);
    fclose(file);

    uint8_t a[32] = {0}, b[32] = {0};
    // Native ActorId: byte 0 is tag; 1..16 UUID payload or 1..20 OID payload.
    a[0] = b[0] = 1;
    a[1] = b[1] = 0x42;
    run(actor_eq, ACTOR.name, "uuid-equal", a, b, true);
    b[16] = 0x03;
    run(actor_eq, ACTOR.name, "uuid-last-byte-different", a, b, false);
    b[16] = 0;
    b[0] = 0;
    run(actor_eq, ACTOR.name, "tag-different", a, b, false);
    a[0] = 0;
    run(actor_eq, ACTOR.name, "oid-equal", a, b, true);
    b[20] = 0x05;
    run(actor_eq, ACTOR.name, "oid-last-byte-different", a, b, false);

    uint8_t x[40] = {0}, y[40] = {0};
    // Native DeltaId: little-endian u64 counter; ActorId begins at byte 8.
    x[0] = y[0] = 0x11;
    x[8] = y[8] = 1;
    x[9] = y[9] = 0x42;
    run(delta_eq, DELTA.name, "counter-uuid-equal", x, y, true);
    y[0] = 0x12;
    run(delta_eq, DELTA.name, "counter-different", x, y, false);
    y[0] = 0x11;
    y[24] = 0x07;
    run(delta_eq, DELTA.name, "uuid-last-byte-different", x, y, false);
    y[24] = 0;
    y[8] = 0;
    run(delta_eq, DELTA.name, "tag-different", x, y, false);
    x[8] = 0;
    run(delta_eq, DELTA.name, "counter-oid-equal", x, y, true);
    y[28] = 0x09;
    run(delta_eq, DELTA.name, "oid-last-byte-different", x, y, false);

    munmap(actor_page, (size_t)sysconf(_SC_PAGESIZE));
    munmap(delta_page, (size_t)sysconf(_SC_PAGESIZE));
    return 0;
}
