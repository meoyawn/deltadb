#ifndef DELTA_PTY_HELPER_H
#define DELTA_PTY_HELPER_H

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

/* function prototypes */
unsigned long _main(int a0,void *a1);
unsigned long _parse_size(char *a0,unsigned short *a1);
unsigned long _send_master(unsigned int a0);
unsigned long _send_bytes(void *a0,unsigned long a1);
unsigned long __error(void);
void __stack_chk_fail(void);
int close(int a0);
int dup2(int a0,int a1);
int execvp(char *a0,char **a1);
int fcntl(int a0,int a1,...);
int ioctl(int a0,unsigned long a1,...);
unsigned long openpty(void);
long send(int a0,void *a1,unsigned long a2,int a3);
long sendmsg(int a0,void *a1,int a2);
int setsid(void);
unsigned long strtoul(char *a0,char **a1,int a2);

#endif /* DELTA_PTY_HELPER_H */
