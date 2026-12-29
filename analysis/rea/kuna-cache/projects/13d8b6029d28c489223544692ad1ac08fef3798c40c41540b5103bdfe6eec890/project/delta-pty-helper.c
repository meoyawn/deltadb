#include "delta-pty-helper.h"

// Function: _main @ 0x100003a0c
unsigned long _main(int a0,void *a1)
{
  unsigned long v1; // stack - 0x38
  int v2; // stack - 0x3c | w0
  int v3; // stack - 0x40 | w0
  unsigned int v4; // stack - 0x30
  unsigned int v5; // w0
  int v6; // w0
  char *v7; // x0
  unsigned long v8; // stack - 0x2c | x0 | x9
  unsigned int v9; // stack - 0x2c
  unsigned int v10; // stack - 0x28 | w9
  unsigned int v11; // stack - 0x24 | w8
  
  v5 = fcntl(3,1);
  if ((v5 != 0xffffffff) && (v5 = fcntl(3,2,(unsigned long)(v5 | 1)), v5 != 0xffffffff)) {
    if (6 <= a0) {
      v1 = 0;
      v7 = ((char **)a1)[1];
      if (((int)_parse_size(v7,&v1) != -1) && (v7 = ((char **)a1)[2], (int)_parse_size(v7,(unsigned long)&v1 | 2) != -1)) {
        v7 = ((char **)a1)[3];
        if (((int)_parse_size(v7,(unsigned long)&v1 | 4) != -1) && (v7 = ((char **)a1)[4], (int)_parse_size(v7,(unsigned long)&v1 | 6) != -1)) {
          v3 = -1;
          v2 = -1;
          v8 = openpty(&v2,&v3,0,0,&v1);
          if ((int)v8 != -1) { // branch-flip
            if (setsid() != -1) { // branch-flip
              if (ioctl(v3,0x20007461,0) != -1) { // branch-flip
                v6 = _send_master(v2);
                if (v6 == -1)
                  return 0x7f;
                close(v2);
                if (dup2(v3,0) != -1) {
                  if (dup2(v3,1) != -1) { // branch-flip
                    if (dup2(v3,2) != -1) { // branch-flip
                      if (3 <= v3)
                        close(v3);
                      v6 = execvp(*(char **)((long)a1 + 0x28),(char **)((long)a1 + 0x28));
                      v11 = *(unsigned int *)__error(v6);
                      v8 = 0x900020001;
                    }
                    else {
                      v11 = *(unsigned int *)__error(0xffffffff);
                      v8 = 0x800020001;
                    }
                  }
                  else {
                    v11 = *(unsigned int *)__error(0xffffffff);
                    v8 = 0x700020001;
                  }
                  v10 = (unsigned int)((unsigned long)v8 >> 0x20);
                  v9 = (unsigned int)v8;
                  v4 = 0x44505459; // return-dupe
                  _send_bytes(&v4,0x10);
                  return 0x7f;
                }
                v11 = *(unsigned int *)__error(0xffffffff);
                v10 = 6;
              }
              else {
                v11 = *(unsigned int *)__error(0xffffffff);
                v10 = 5;
              }
            }
            else {
              v11 = *(unsigned int *)__error(0xffffffff);
              v10 = 4;
            }
          }
          else {
            v11 = *(unsigned int *)__error(v8);
            v10 = 3;
          }
          v9 = 0x20001; // return-dupe
          v4 = 0x44505459;
          _send_bytes(&v4,0x10);
          return 0x7f;
        }
      }
    }
    v9 = 0x20001;
    v11 = (unsigned int)((unsigned long)dat_100003f60 >> 0x20);
    v10 = (unsigned int)dat_100003f60;
  }
  else {
    v11 = *(unsigned int *)__error(v5);
    v10 = 2;
    v9 = 0x20001;
  }
  v4 = 0x44505459;
  _send_bytes(&v4,0x10);
  return 0x7f;
}

// Function: _parse_size @ 0x100003cd4
unsigned long _parse_size(char *a0,unsigned short *a1) // return-dupe
{
  char *v1; // stack - 0x38 | x8
  unsigned long v2; // x0 | x21
  
  v1 = NULL;
  *(unsigned int *)__error() = 0;
  v2 = strtoul(a0,&v1,10);
  if (((!*(int *)__error()) && (v1 != a0)) && (!*v1 && !(v2 >> 0x10))) {
    *a1 = (short)v2;
    return 0;
  }
  return 0xffffffff;
}

// Function: _send_master @ 0x100003d60
unsigned long _send_master(unsigned int a0)
{
  unsigned long n; // x0
  unsigned long v1; // stack - 0x80
  unsigned long v2; // d0 | ram 0x100003f80 | stack - 0x40
  unsigned long *v3; // stack - 0x50 | x8
  unsigned long v4; // d0 | ram 0x100003f70 | stack - 0x28
  unsigned long v6; // x0
  unsigned int v7; // stack - 0x78
  unsigned long *v8; // stack - 0x70 | x8
  unsigned int v9; // stack - 0x68
  unsigned long *v10; // stack - 0x60 | x9
  unsigned long v11; // d0 | ram 0x100003f68 | stack - 0x58
  unsigned long v12; // stack - 0x48
  unsigned long v13; // q0 | ram 0x100003f88 | stack - 0x38
  unsigned int v14; // stack - 0x20
  unsigned int v15; // stack - 0x1c | w0
  long v16; // stack - 0x18 | x8
  
  v16 = *dat_100004010;
  v2 = dat_100003f80;
  v13 = dat_100003f88;
  v3 = &v2;
  v12 = 0x10;
  v1 = 0;
  v7 = 0;
  v8 = (unsigned long *)&v3;
  v9 = 1;
  v10 = &v4;
  v11 = dat_100003f68;
  v4 = dat_100003f70;
  v14 = 1;
  v15 = a0;
  do {
    n = sendmsg(3,&v1,0);
    if (n != -1) {
      if (0xfffffffffffffff0 <= (unsigned long)(n - 0x11U)) {
        v6 = _send_bytes((long)&v2 + n,0x10 - n);
        goto label_100003e2c;
      }
      break;
    }
  } while (*(int *)__error() == 4);
  v6 = 0xffffffff;
label_100003e2c:
  if (*dat_100004010 != v16)
    __stack_chk_fail(); // no-return
  return v6;
}

// Function: _send_bytes @ 0x100003e54
unsigned long _send_bytes(void *a0,unsigned long a1)
{
  long n; // x0
  
  if (!a1)
    return 0;
  while( true ) {
    n = send(3,a0,a1,0);
    if (1 <= n) { // branch-flip
      a0 = &((char *)a0)[n];
      a1 -= n;
    }
    else if ((n != -1) || (*(int *)__error() != 4))
      return 0xffffffff;
    if (!a1)
      return 0;
  }
}

// Function: __error @ 0x100003ed0
unsigned long __error(void)
{
  unsigned long v1; // x0
  
  v1 = __error(); // jump-as-call
  return v1;
}

// Function: __stack_chk_fail @ 0x100003edc
void __stack_chk_fail(void)
{
  __stack_chk_fail(); // jump-as-call
}

// Function: close @ 0x100003ee8
int close(int a0)
{
  return close(a0); // jump-as-call
}

// Function: dup2 @ 0x100003ef4
int dup2(int a0,int a1)
{
  return dup2(a0,a1); // jump-as-call
}

// Function: execvp @ 0x100003f00
int execvp(char *a0,char **a1)
{
  int v1; // w0
  
  v1 = execvp((int)a0); // jump-as-call
  return v1;
}

// Function: fcntl @ 0x100003f0c
int fcntl(int a0,int a1,...)
{
  return fcntl(a0,a1); // jump-as-call
}

// Function: ioctl @ 0x100003f18
int ioctl(int a0,unsigned long a1,...)
{
  return ioctl(a0); // jump-as-call
}

// Function: openpty @ 0x100003f24
unsigned long openpty(void)
{
  unsigned long v1; // x0
  
  v1 = openpty(); // jump-as-call
  return v1;
}

// Function: send @ 0x100003f30
long send(int a0,void *a1,unsigned long a2,int a3)
{
  long v1; // x0
  
  v1 = send(a0,a1,a2,a3); // jump-as-call
  return v1;
}

// Function: sendmsg @ 0x100003f3c
long sendmsg(int a0,void *a1,int a2)
{
  long v1; // x0
  
  v1 = sendmsg(a0,a1,a2); // jump-as-call
  return v1;
}

// Function: setsid @ 0x100003f48
int setsid(void)
{
  int v1; // w0
  
  v1 = setsid(); // jump-as-call
  return v1;
}

// Function: strtoul @ 0x100003f54
unsigned long strtoul(char *a0,char **a1,int a2)
{
  unsigned long v1; // x0
  
  v1 = strtoul(a0,a1,a2); // jump-as-call
  return v1;
}

