#ifndef DELTA_APP_H
#define DELTA_APP_H

/* kuna recompile prelude (generated): core scalar typedefs */
#include <stdbool.h>
/* target pointers are 8 bytes: compile for that data model, or a
   `T *` member of a different width moves every field after it */

typedef double float8;
typedef float float4;
typedef int int4;
typedef int wchar4;
typedef long double float10; /* sizeof may differ */
typedef long double float16; /* sizeof may differ */
typedef long long int8;
typedef short int2;
typedef short wchar2;
typedef signed char int1;
typedef unsigned char code; /* pseudo (function body) type */
typedef unsigned char uint1;
typedef unsigned char xunknown1;
typedef unsigned int uint4;
typedef unsigned int xunknown4;
typedef unsigned long long uint8;
typedef unsigned long long xunknown8;
typedef unsigned short uint2;
typedef unsigned short xunknown2;

/* the Ghidra/kuna `undefined` family */
typedef unsigned char undefined;
typedef unsigned char undefined1;
typedef unsigned short undefined2;
typedef unsigned int undefined3; /* 3 bytes in the decompiler; sizeof differs */
typedef unsigned int undefined4;
typedef unsigned long long undefined5; /* 5 bytes in the decompiler; sizeof differs */
typedef unsigned long long undefined6; /* 6 bytes in the decompiler; sizeof differs */
typedef unsigned long long undefined7; /* 7 bytes in the decompiler; sizeof differs */
typedef unsigned long long undefined8;
typedef struct { unsigned char b[16]; } undefined16;
typedef struct { unsigned char b[32]; } undefined32;

/* user-defined types */
typedef struct implementation implementation; /* opaque */
typedef struct struct_0 struct_0;
typedef struct struct_1 struct_1;
typedef struct struct_2 struct_2;
typedef struct struct_3 struct_3;

struct struct_0 {
    unsigned char *field_0x0;
    long field_0x8;
};

struct struct_1 {
    char field_0x0;
    char field_0x1[79];
    unsigned long field_0x50;
    unsigned long field_0x58;
    unsigned char field_0x60;
    char field_0x61[7];
};

struct struct_2 {
    char field_0x0;
    char field_0x1[3];
    unsigned int field_0x4;
    unsigned long field_0x8;
    unsigned long field_0x10;
    unsigned long field_0x18;
    unsigned long field_0x20;
    unsigned long field_0x28;
    unsigned long field_0x30;
    unsigned long field_0x38;
    unsigned long field_0x40;
    unsigned long field_0x48;
    unsigned long field_0x50;
    unsigned long field_0x58;
    char field_0x60;
    char field_0x61[27];
    unsigned int field_0x7c;
    char field_0x80;
    char field_0x81[3];
    unsigned int field_0x84;
    unsigned long field_0x88;
    unsigned long field_0x90;
    unsigned long field_0x98;
    unsigned long field_0xa0;
    unsigned long field_0xa8;
    unsigned long field_0xb0;
    unsigned long field_0xb8;
    unsigned long field_0xc0;
    unsigned long field_0xc8;
    unsigned long field_0xd0;
    unsigned long field_0xd8;
    unsigned long field_0xe0;
    unsigned long field_0xe8;
    unsigned long field_0xf0;
    unsigned long field_0xf8;
};

struct struct_3 {
    unsigned int field_0x0;
    unsigned int field_0x4;
    long field_0x8;
};


/* globals the code names by address */
extern char dat_1092175fc;
extern char dat_10921761c;
extern char dat_10921763a;
extern char dat_109217656;
extern char dat_109217677;
extern char dat_109217692;
extern char dat_1092176b3;

/* function prototypes */
char __RNvNtCs3D23YHuNlAj_7deltadb14git_attributes17parse_config_bool(unsigned char *a0,unsigned long a1);
bool __RNvNtCs3D23YHuNlAj_7deltadb3eol24tracked_content_has_crlf(unsigned char *a0,unsigned long a1);
void __RINvXsg_NtCs3D23YHuNlAj_7deltadb5pointNtB6_5PointNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB8_(struct_3 *a0,unsigned long a1,char *a2);
unsigned long __RINvXsg_NtCs3D23YHuNlAj_7deltadb5pointNtB6_5PointNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB8_(unsigned int *a0,long *a1);
undefined16 __RNvNtCs3D23YHuNlAj_7deltadb13buffer_anchor16read_link_varint(struct_0 *a0);
void __RNvNtCs3D23YHuNlAj_7deltadb13buffer_anchor19write_link_fragment(struct_1 *a0,unsigned long a1,long *a2);
void __RNvNtCs3D23YHuNlAj_7deltadb13buffer_anchor28decode_compact_link_location(struct_2 *a0,unsigned char *a1,long a2,unsigned long a3);
void __RNvNtCs3D23YHuNlAj_7deltadb13buffer_anchor28encode_compact_link_location(long *a0,unsigned char *a1,unsigned char *a2);

#endif /* DELTA_APP_H */
