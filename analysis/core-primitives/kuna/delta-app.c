#include "delta-app.h"

// Function: __RNvNtCs3D23YHuNlAj_7deltadb14git_attributes17parse_config_bool @ 0x105e50b04
char __RNvNtCs3D23YHuNlAj_7deltadb14git_attributes17parse_config_bool(unsigned char *a0,unsigned long a1)
{
  unsigned int v1; // w12
  long v2; // stack - 0x28 | x8
  bool v3; // tmpzr | w0 | zr
  char v4; // w0
  unsigned char v5; // w8
  long v6; // x8
  long v7; // x8
  unsigned long v8; // x9
  unsigned long v9; // x1 | x9
  unsigned char v10; // w10 | w8 | w9
  unsigned char *v11; // x10
  unsigned char *v12; // x0 | x10 | x8
  unsigned __int128 v13; // x1:x0
  unsigned long v14; // stack - 0x20 | x0
  unsigned long v15; // stack - 0x18 | x1
  
  if (!a0) {
    v3 = 1;
    return v3;
  }
  switch(a1) { // branch-flip
    case 0:
      v3 = 0;
      return v3;
    case 2:
      v5 = 0x20;
      v10 = v5;
      if (0x1a <= (unsigned int)*a0 - 0x41)
        v10 = 0;
      v10 |= *a0;
      if (v10 != 0x6e) { // branch-flip
        if (v10 == 0x6f) {
          v10 = 0x20;
          if (0x1a <= (unsigned int)a0[1] - 0x41)
            v10 = 0;
          if ((v10 | a0[1]) == 0x6e)
            return 1;
        }
      }
      else {
        if (0x1a <= (unsigned int)a0[1] - 0x41)
          v5 = 0;
        if ((v5 | a0[1]) == 0x6f)
          return 0;
      }
      break;
    case 3:
      v5 = 0x20;
      v10 = v5;
      if (0x1a <= (unsigned int)*a0 - 0x41)
        v10 = 0;
      v10 |= *a0;
      if (v10 != 0x6f) { // branch-flip
        if (v10 == 0x79) {
          v5 = 0x20;
          v10 = v5;
          if (0x1a <= (unsigned int)a0[1] - 0x41)
            v10 = 0;
          if ((v10 | a0[1]) == 0x65) {
            if (0x1a <= (unsigned int)a0[2] - 0x41)
              v5 = 0;
            if ((v5 | a0[2]) == 0x73)
              return 1;
          }
        }
      }
      else {
        if (0x1a <= (unsigned int)a0[1] - 0x41)
          v5 = 0;
        if ((v5 | a0[1]) == 0x66) {
          v10 = 0x20;
          if (0x1a <= (unsigned int)a0[2] - 0x41)
            v10 = 0;
          if ((v10 | a0[2]) == 0x66)
            return 0;
        }
      }
      break;
    case 4:
      v5 = 0x20;
      v10 = v5;
      if (0x1a <= (unsigned int)*a0 - 0x41)
        v10 = 0;
      if ((v10 | *a0) == 0x74) {
        if (0x1a <= (unsigned int)a0[1] - 0x41)
          v5 = 0;
        if ((v5 | a0[1]) == 0x72) {
          v5 = 0x20;
          v10 = v5;
          if (0x1a <= (unsigned int)a0[2] - 0x41)
            v10 = 0;
          if ((v10 | a0[2]) == 0x75) {
            if (0x1a <= (unsigned int)a0[3] - 0x41)
              v5 = 0;
            if ((v5 | a0[3]) == 0x65)
              return 1;
          }
        }
      }
      break;
    case 5:
      v5 = 0x20;
      v10 = v5;
      if (0x1a <= (unsigned int)*a0 - 0x41)
        v10 = 0;
      if ((v10 | *a0) == 0x66) {
        if (0x1a <= (unsigned int)a0[1] - 0x41)
          v5 = 0;
        if ((v5 | a0[1]) == 0x61) {
          v5 = 0x20;
          v10 = v5;
          if (0x1a <= (unsigned int)a0[2] - 0x41)
            v10 = 0;
          if ((v10 | a0[2]) == 0x6c) {
            if (0x1a <= (unsigned int)a0[3] - 0x41)
              v5 = 0;
            if ((v5 | a0[3]) == 0x73) {
              v10 = 0x20;
              if (0x1a <= (unsigned int)a0[4] - 0x41)
                v10 = 0;
              if ((v10 | a0[4]) == 0x65)
                return 0;
            }
          }
        }
      }
    
  }
  __RNvMNtCs8Mbv00yxnRz_4core3stre9from_utf8(&v2);
  if (v2 == 1) {
    v4 = 2;
    return v4;
  }
  v13 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs3D23YHuNlAj_7deltadb(v14,v15);
  v9 = SUB168(v13,8);
  v12 = SUB168(v13,0);
  if (v9) {
    v8 = v9 - 1;
    if (v8) // branch-flip
      v10 = *v12;
    else {
      v10 = *v12;
      if (v10 == 0x2b)
        return 2;
      if (v10 == 0x2d)
        return 2;
    }
    if (v10 != 0x2d) { // branch-flip
      if (v10 == 0x2b) {
        v12 = &v12[1];
        v9 = v8;
      }
      if (0x10 <= v9) { // branch-flip
        v6 = 0;
        do {
          v7 = v6 * 10;
          if (SUB168(SEXT816(v6) * SEXT816(10),8) != v7 >> 0x3f)
            return 2;
          v11 = &v12[1];
          v1 = (unsigned int)*v12 - 0x30;
          if (9 < v1)
            return 2;
          v6 = v7 + (unsigned long)v1;
          if (SCARRY8(v7,(unsigned long)v1))
            return 2;
          v9 -= 1;
          v12 = v11;
        } while (v9);
      }
      else {
        v6 = 0;
        while (v9) {
          v11 = &v12[1];
          if (9 < (unsigned int)*v12 - 0x30)
            return 2;
          v6 = v6 * 10 + (unsigned long)((unsigned int)*v12 - 0x30);
          v9 -= 1;
          v12 = v11;
        }
      }
    }
    else if (0x11 <= v9) { // branch-flip
      v6 = 0;
      v12 = &v12[1];
      do {
        v7 = v6 * 10;
        if (SUB168(SEXT816(v6) * SEXT816(10),8) != v7 >> 0x3f)
          return 2;
        v11 = &v12[1];
        v1 = (unsigned int)*v12 - 0x30;
        if (9 < v1)
          return 2;
        v6 = v7 - (unsigned long)v1;
        if (SBORROW8(v7,(unsigned long)v1))
          return 2;
        v8 -= 1;
        v12 = v11;
      } while (v8);
    }
    else {
      v6 = 0;
      v12 = &v12[1];
      while (v8) {
        v11 = &v12[1];
        if (9 < (unsigned int)*v12 - 0x30)
          return 2;
        v6 = v6 * 10 - (unsigned long)((unsigned int)*v12 - 0x30);
        v8 -= 1;
        v12 = v11;
      }
    }
    v3 = v6 != 0;
    return v3;
  }
  v4 = 2;
  return v4;
}

// Function: __RNvNtCs3D23YHuNlAj_7deltadb3eol24tracked_content_has_crlf @ 0x10611d81c
bool __RNvNtCs3D23YHuNlAj_7deltadb3eol24tracked_content_has_crlf(unsigned char *a0,unsigned long a1)
{
  unsigned char *v1; // x8
  unsigned short v2; // q0 | q1
  unsigned short v3; // q0 | q1
  unsigned short v4; // q0 | q1
  unsigned char *v5; // x0 | x17 | x9
  unsigned char *v6; // x0 | x17 | x9
  long v7; // x9
  unsigned long v8; // x10
  unsigned long v9; // x10 | x11
  long v10; // x12
  long v11; // x13
  unsigned char v12; // w16
  unsigned char *v13; // x0 | x17
  unsigned short v14; // h0 | h1
  unsigned int v15; // s0 | s1
  undefined6 v16; // d0 | d1
  char v17 [16]; // d0 | q0
  char v18 [16]; // d0 | q0
  char v19 [16]; // b1 | d1 | h1 | q1 | s1
  char v20 [16]; // d1 | q1
  
  if (a1) {
    v1 = &a0[a1];
    if (0x10 <= a1) { // branch-flip
      v14 = CONCAT11(-(a0[1] == 0xd),-(*a0 == 0xd));
      v15 = CONCAT13(-(a0[3] == 0xd),CONCAT12(-(a0[2] == 0xd),v14));
      v16 = CONCAT15(-(a0[5] == 0xd),CONCAT14(-(a0[4] == 0xd),v15));
      *(unsigned long *)v17 = CONCAT17(-(a0[7] == 0xd),CONCAT16(-(a0[6] == 0xd),v16));
      v17[8] = -(a0[8] == 0xd);
      v17[9] = -(a0[9] == 0xd);
      v17[10] = -(a0[10] == 0xd);
      v17[0xb] = -(a0[0xb] == 0xd);
      v17[0xc] = -(a0[0xc] == 0xd);
      v17[0xd] = -(a0[0xd] == 0xd);
      v17[0xe] = -(a0[0xe] == 0xd);
      v17[0xf] = -(a0[0xf] == 0xd);
      v4 = CONCAT11(v17[9],v17[8]);
      v3 = CONCAT11(v17[0xb],v17[10]);
      v2 = CONCAT11(v17[0xd],v17[0xc]);
      if (!(CONCAT17((char)(SUB162(*(unsigned __int128 *)v17,0xe) >> 4),CONCAT16((char)(v2 >> 4),CONCAT15((char)(v3 >> 4),CONCAT14((char)(v4 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v17 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v16 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v15 >> 0x14),(char)(v14 >> 4)))))))) & 0x8888888888888888)) {
        v9 = 0x10 - ((unsigned long)a0 & 0xf);
        v5 = &a0[v9];
        if ((0x40 <= a1) && (v9 <= a1 - 0x40)) {
          do {
            v19[0] = -((char)((-(v5[0x30] == 0xd) | -(v5[0x10] == 0xd) | -(*v5 == 0xd) | -(v5[0x20] == 0xd)) << 7) < '\0');
            v19[1] = -((char)((-(v5[0x31] == 0xd) | -(v5[0x11] == 0xd) | -(v5[1] == 0xd) | -(v5[0x21] == 0xd)) << 7) < '\0');
            v19[2] = -((char)((-(v5[0x32] == 0xd) | -(v5[0x12] == 0xd) | -(v5[2] == 0xd) | -(v5[0x22] == 0xd)) << 7) < '\0');
            v19[3] = -((char)((-(v5[0x33] == 0xd) | -(v5[0x13] == 0xd) | -(v5[3] == 0xd) | -(v5[0x23] == 0xd)) << 7) < '\0');
            v19[4] = -((char)((-(v5[0x34] == 0xd) | -(v5[0x14] == 0xd) | -(v5[4] == 0xd) | -(v5[0x24] == 0xd)) << 7) < '\0');
            v19[5] = -((char)((-(v5[0x35] == 0xd) | -(v5[0x15] == 0xd) | -(v5[5] == 0xd) | -(v5[0x25] == 0xd)) << 7) < '\0');
            v19[6] = -((char)((-(v5[0x36] == 0xd) | -(v5[0x16] == 0xd) | -(v5[6] == 0xd) | -(v5[0x26] == 0xd)) << 7) < '\0');
            v19[7] = -((char)((-(v5[0x37] == 0xd) | -(v5[0x17] == 0xd) | -(v5[7] == 0xd) | -(v5[0x27] == 0xd)) << 7) < '\0');
            v19[8] = -((char)((-(v5[0x38] == 0xd) | -(v5[0x18] == 0xd) | -(v5[8] == 0xd) | -(v5[0x28] == 0xd)) << 7) < '\0');
            v19[9] = -((char)((-(v5[0x39] == 0xd) | -(v5[0x19] == 0xd) | -(v5[9] == 0xd) | -(v5[0x29] == 0xd)) << 7) < '\0');
            v19[10] = -((char)((-(v5[0x3a] == 0xd) | -(v5[0x1a] == 0xd) | -(v5[10] == 0xd) | -(v5[0x2a] == 0xd)) << 7) < '\0');
            v19[0xb] = -((char)((-(v5[0x3b] == 0xd) | -(v5[0x1b] == 0xd) | -(v5[0xb] == 0xd) | -(v5[0x2b] == 0xd)) << 7) < '\0');
            v19[0xc] = -((char)((-(v5[0x3c] == 0xd) | -(v5[0x1c] == 0xd) | -(v5[0xc] == 0xd) | -(v5[0x2c] == 0xd)) << 7) < '\0');
            v19[0xd] = -((char)((-(v5[0x3d] == 0xd) | -(v5[0x1d] == 0xd) | -(v5[0xd] == 0xd) | -(v5[0x2d] == 0xd)) << 7) < '\0');
            v19[0xe] = -((char)((-(v5[0x3e] == 0xd) | -(v5[0x1e] == 0xd) | -(v5[0xe] == 0xd) | -(v5[0x2e] == 0xd)) << 7) < '\0');
            v19[0xf] = -((char)((-(v5[0x3f] == 0xd) | -(v5[0x1f] == 0xd) | -(v5[0xf] == 0xd) | -(v5[0x2f] == 0xd)) << 7) < '\0');
            if (SUB168(NEON_umaxp(*(unsigned __int128 *)v19,*(unsigned __int128 *)v19,1),0)) goto label_10611d868;
            v5 = &v5[0x40];
          } while (v5 <= &v1[-0x40]);
        }
        do {
          if (&v1[-0x10] < v5) {
            if (v1 <= v5)
              return 0;
            v14 = CONCAT11(-(v1[-0xf] == 0xd),-(v1[-0x10] == 0xd));
            v15 = CONCAT13(-(v1[-0xd] == 0xd),CONCAT12(-(v1[-0xe] == 0xd),v14));
            v16 = CONCAT15(-(v1[-0xb] == 0xd),CONCAT14(-(v1[-0xc] == 0xd),v15));
            *(unsigned long *)v18 = CONCAT17(-(v1[-9] == 0xd),CONCAT16(-(v1[-10] == 0xd),v16));
            v18[8] = -(v1[-8] == 0xd);
            v18[9] = -(v1[-7] == 0xd);
            v18[10] = -(v1[-6] == 0xd);
            v18[0xb] = -(v1[-5] == 0xd);
            v18[0xc] = -(v1[-4] == 0xd);
            v18[0xd] = -(v1[-3] == 0xd);
            v18[0xe] = -(v1[-2] == 0xd);
            v18[0xf] = -(v1[-1] == 0xd);
            v4 = CONCAT11(v18[9],v18[8]);
            v3 = CONCAT11(v18[0xb],v18[10]);
            v2 = CONCAT11(v18[0xd],v18[0xc]);
            if (!(CONCAT17((char)(SUB162(*(unsigned __int128 *)v18,0xe) >> 4),CONCAT16((char)(v2 >> 4),CONCAT15((char)(v3 >> 4),CONCAT14((char)(v4 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v18 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v16 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v15 >> 0x14),(char)(v14 >> 4)))))))) & 0x8888888888888888))
              return 0;
            break;
          }
          v6 = &v5[0x10];
          v14 = CONCAT11(-(v5[1] == 0xd),-(*v5 == 0xd));
          v15 = CONCAT13(-(v5[3] == 0xd),CONCAT12(-(v5[2] == 0xd),v14));
          v16 = CONCAT15(-(v5[5] == 0xd),CONCAT14(-(v5[4] == 0xd),v15));
          *(unsigned long *)v20 = CONCAT17(-(v5[7] == 0xd),CONCAT16(-(v5[6] == 0xd),v16));
          v20[8] = -(v5[8] == 0xd);
          v20[9] = -(v5[9] == 0xd);
          v20[10] = -(v5[10] == 0xd);
          v20[0xb] = -(v5[0xb] == 0xd);
          v20[0xc] = -(v5[0xc] == 0xd);
          v20[0xd] = -(v5[0xd] == 0xd);
          v20[0xe] = -(v5[0xe] == 0xd);
          v20[0xf] = -(v5[0xf] == 0xd);
          v4 = CONCAT11(v20[9],v20[8]);
          v3 = CONCAT11(v20[0xb],v20[10]);
          v2 = CONCAT11(v20[0xd],v20[0xc]);
          v5 = v6;
        } while (!(CONCAT17((char)(SUB162(*(unsigned __int128 *)v20,0xe) >> 4),CONCAT16((char)(v2 >> 4),CONCAT15((char)(v3 >> 4),CONCAT14((char)(v4 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v20 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v16 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v15 >> 0x14),(char)(v14 >> 4)))))))) & 0x8888888888888888));
      }
label_10611d868:
      v10 = 0;
      v8 = 0;
      v9 = 0;
      v11 = 0;
      v7 = 0;
      do {
        v5 = &a0[1];
        v12 = *a0;
        if (v12 != 10) {
          if (v12 != 0x7f) { // branch-flip
            if (v12 != 0xd) { // branch-flip
label_10611d8fc:
              if (0x20 <= v12) { // branch-flip
label_10611d918:
                v9 += 1;
              }
              else {
                if (v12 <= 0x1b) {
                  if (1 << (unsigned long)(v12 & 0x1f) & 0x8003700U) goto label_10611d918;
                  if (!v12)
                    v11 += 1;
                }
                v8 += 1;
              }
            }
            else {
              if (v5 == v1) {
label_10611d93c:
                if (v10 != -1)
                  return 0;
                goto label_10611d960;
              }
              v6 = v5;
              while( true ) {
                v13 = &v6[1];
                v12 = *v6;
                if (v12 == 10) break;
                if (v12 != 0xd) {
                  v5 = &v5[1];
                  v10 += 1;
                  if (v12 != 0x7f) goto label_10611d8fc;
                  goto label_10611d88c;
                }
                v10 += 1;
                v5 = v13;
                v6 = v13;
                if (v13 == v1) goto label_10611d93c;
              }
              v7 += 1;
              v5 = &v5[1];
            }
          }
          else {
label_10611d88c:
            v8 += 1;
            v12 = 0x7f;
          }
        }
        a0 = v5;
      } while (v5 != v1);
      v8 -= v12 == 0x1a;
      if (!v10) {
label_10611d960:
        if ((!v11) && (v8 <= v9 >> 7))
          return v7 != 0;
      }
    }
    else {
      v5 = a0;
      do {
        v6 = &v5[1];
        if (*v5 == 0xd) goto label_10611d868;
        a1 -= 1;
        v5 = v6;
      } while (a1);
    }
  }
  return 0;
}

// Function: __RINvXsg_NtCs3D23YHuNlAj_7deltadb5pointNtB6_5PointNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB8_ @ 0x1061cce90
void __RINvXsg_NtCs3D23YHuNlAj_7deltadb5pointNtB6_5PointNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB8_(struct_3 *a0,unsigned long a1,char *a2)
{
  char v1; // w24
  unsigned int v2; // stack - 0xac | w23
  char v3; // stack - 0x70 | stack - 0x90 | w8
  char v4 [16]; // stack - 0xd1
  char v5 [4]; // q0 | stack - 0x6d | stack - 0x6f | stack - 0x70 | stack - 0x8d | stack - 0x8f | stack - 0x90 | w8 | w9
  int v6; // stack - 0xb0 | w8
  char v7; // stack - 0xd2 | tmpzr | w8 | zr
  char v8 [16]; // stack - 0xc0
  char v9; // stack - 0xc1 | w21
  char *v10; // stack - 0xa0
  long v11; // x0
  unsigned long v12; // x0
  int v13; // w22
  unsigned int v14; // stack - 0xac | w21 | w23
  unsigned long v15; // stack - 0x98
  unsigned short v16; // stack - 0x6f | stack - 0x8f | w9
  char v17; // stack - 0x6d | stack - 0x8d | w9
  unsigned int v18; // stack - 0x6c | stack - 0x8c | w22 | w9
  unsigned long v19; // stack - 0x68 | stack - 0x88 | x10
  char v20 [12]; // stack - 0x6c | stack - 0x8c | w22 | w9
  unsigned long v21; // stack - 0x68
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v3);
  if (v3 != '\xff') { // branch-flip
    v5[3] = v17;
    *(unsigned short *)&v5[1] = v16;
    v20 = SUB1612(*(unsigned __int128 *)v5,4);
    v5[0] = v3;
    v20 = v18;
    v21 = (void *)v19;
    v11 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(v5);
  }
  else if (v18) { // branch-flip
    v1 = *a2;
    if (v1 == '\x01') {
      *(unsigned __int128 *)v5 = *(char (*)[16])&a2[1];
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v4,v5,0);
    }
    v7 = v1 == '\x01';
    __RINvXs9_CscrEF41KkH36_9versionedmNtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(&v6,a1,&v7);
    if (v6 != 1) { // branch-flip
      v2 = v14;
      if (v18 == 1) {
        v11 = __RNCINvXsg_NtCs3D23YHuNlAj_7deltadb5pointNtB8_5PointNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs3_0Ba_();
        goto label_1061cd080;
      }
      if (v1) {
        *(unsigned __int128 *)v5 = *(char (*)[16])&a2[1];
        __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v8,v5,1);
      }
      v9 = v1 != '\0';
      __RINvXs9_CscrEF41KkH36_9versionedmNtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(&v6,a1,&v9);
      if (v6 != 1) {
        if (3 <= v18) {
          v13 = v18 - 2;
          do {
            v11 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
            if (v11) goto label_1061cd080;
            v13 -= 1;
          } while (v13);
        }
        a0->field_0x4 = v2;
        *(unsigned int *)&a0->field_0x8 = v14;
        a0->field_0x0 = 0;
        return;
      }
      v12 = 0x1094341ee;
    }
    else {
      v12 = 0x109434224;
    }
    *(char ***)v5 = &v10;
    v21 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    v15 = 0x15;
    v10 = (char *)0x1091d43b3;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v3,v12,v5);
    *(unsigned long *)v5 = (char **)0xffffffffffffffff;
    v11 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v3,v5);
  }
  else {
    v11 = __RNCINvXsg_NtCs3D23YHuNlAj_7deltadb5pointNtB8_5PointNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs2_0Ba_();
  }
label_1061cd080:
  a0->field_0x8 = v11;
  a0->field_0x0 = 1;
  return;
}

// Function: __RINvXsg_NtCs3D23YHuNlAj_7deltadb5pointNtB6_5PointNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB8_ @ 0x1061cd0a4
unsigned long __RINvXsg_NtCs3D23YHuNlAj_7deltadb5pointNtB6_5PointNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB8_(unsigned int *a0,long *a1)
{
  long v1; // stack - 0x30 | x0
  long v2; // x1
  unsigned long v3; // stack - 0x28
  
  v2 = a1[2];
  if (*a1 == v2) {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v2,1,1,1);
    v2 = a1[2];
  }
  *(char *)(a1[1] + v2) = 0x92;
  a1[2] = v2 + 1;
  __RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v1,a1,*a0);
  if (v1 == 2) {
    __RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v1,a1,a0[1]);
    if (v1 == 2)
      return 0;
  }
  return __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCs3D23YHuNlAj_7deltadb(v1,v3); // tail-call
}

// Function: __RNvNtCs3D23YHuNlAj_7deltadb13buffer_anchor16read_link_varint @ 0x1061d1590
undefined16 __RNvNtCs3D23YHuNlAj_7deltadb13buffer_anchor16read_link_varint(struct_0 *a0)
{
  char v1 [16]; // x1
  char v2 [16]; // x1:x0
  char v3 [16]; // x1:x0
  char v4 [16]; // x1:x0
  unsigned long v5; // x1
  long v6; // x8
  unsigned char *v7; // x11 | x9
  unsigned char v8; // w10 | w11 | w12
  
  v6 = a0->field_0x8;
  if (!v6) {
    *(unsigned long *)&v3[8] = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb("truncated link location",0x17); // return-dupe
    *(unsigned long *)v3 = 1;
    return *(unsigned __int128 *)v3;
  }
  v7 = a0->field_0x0;
  v8 = *v7;
  a0->field_0x0 = &v7[1];
  a0->field_0x8 = v6 + -1;
  v5 = v8 & 0x7fUL;
  if ((char)v8 <= '\xff') {
    if (!(v6 + -1)) {
      *(unsigned long *)&v3[8] = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb("truncated link location",0x17);
      *(unsigned long *)v3 = 1;
      return *(unsigned __int128 *)v3;
    }
    a0->field_0x0 = &v7[2];
    a0->field_0x8 = v6 + -2;
    v8 = v7[1];
    v5 |= (v8 & 0x7fUL) << 7;
    if ((char)v8 <= '\xff') {
      if (!(v6 + -2)) {
        *(unsigned long *)&v3[8] = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb("truncated link location",0x17);
        *(unsigned long *)v3 = 1;
        return *(unsigned __int128 *)v3;
      }
      a0->field_0x0 = &v7[3];
      a0->field_0x8 = v6 + -3;
      v8 = v7[2];
      v5 |= (v8 & 0x7fUL) << 0xe;
      if ((char)v8 <= '\xff') {
        if (!(v6 + -3)) {
          *(unsigned long *)&v3[8] = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb("truncated link location",0x17);
          *(unsigned long *)v3 = 1;
          return *(unsigned __int128 *)v3;
        }
        a0->field_0x0 = &v7[4];
        a0->field_0x8 = v6 + -4;
        v8 = v7[3];
        v5 |= (v8 & 0x7fUL) << 0x15;
        if ((char)v8 <= '\xff') {
          if (!(v6 + -4)) {
            *(unsigned long *)&v3[8] = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb("truncated link location",0x17);
            *(unsigned long *)v3 = 1;
            return *(unsigned __int128 *)v3;
          }
          a0->field_0x0 = &v7[5];
          a0->field_0x8 = v6 + -5;
          v8 = v7[4];
          v5 |= (v8 & 0x7fUL) << 0x1c;
          if ((char)v8 <= '\xff') {
            if (!(v6 + -5)) {
              *(unsigned long *)&v3[8] = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb("truncated link location",0x17);
              *(unsigned long *)v3 = 1;
              return *(unsigned __int128 *)v3;
            }
            a0->field_0x0 = &v7[6];
            a0->field_0x8 = v6 + -6;
            v8 = v7[5];
            v5 |= (unsigned long)((int)(char)v8 & 0x7f) << 0x23;
            if ((char)v8 <= -1) {
              if (!(v6 + -6)) {
                *(unsigned long *)&v3[8] = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb("truncated link location",0x17);
                *(unsigned long *)v3 = 1;
                return *(unsigned __int128 *)v3;
              }
              a0->field_0x0 = &v7[7];
              a0->field_0x8 = v6 + -7;
              v8 = v7[6];
              v5 |= (unsigned long)((int)(char)v8 & 0x7f) << 0x2a;
              if ((char)v8 <= -1) {
                if (!(v6 + -7)) {
                  *(unsigned long *)&v3[8] = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb("truncated link location",0x17);
                  *(unsigned long *)v3 = 1;
                  return *(unsigned __int128 *)v3;
                }
                a0->field_0x0 = &v7[8];
                a0->field_0x8 = v6 + -8;
                v8 = v7[7];
                v5 |= (unsigned long)((int)(char)v8 & 0x7f) << 0x31;
                if ((char)v8 <= -1) {
                  if (!(v6 + -8)) {
                    *(unsigned long *)&v3[8] = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb("truncated link location",0x17);
                    *(unsigned long *)v3 = 1;
                    return *(unsigned __int128 *)v3;
                  }
                  a0->field_0x0 = &v7[9];
                  a0->field_0x8 = v6 + -9;
                  v8 = v7[8];
                  v5 |= (unsigned long)((int)(char)v8 & 0x7f) << 0x38;
                  if ((char)v8 < 0) {
                    if (!(v6 + -9)) {
                      *(unsigned long *)&v3[8] = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb("truncated link location",0x17);
                      *(unsigned long *)v3 = 1;
                      return *(unsigned __int128 *)v3;
                    }
                    a0->field_0x0 = &v7[10];
                    a0->field_0x8 = v6 + -10;
                    v8 = v7[9];
                    if (1 < v8) {
                      *(unsigned long *)&v4[8] = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(0x1092175d0,0x14);
                      *(unsigned long *)v4 = 1;
                      return *(unsigned __int128 *)v4;
                    }
                    v5 |= (unsigned long)v8 << 0x3f;
                    if (v8) {
                      *(unsigned long *)&v1[8] = 0;
                      *(unsigned long *)v1 = v5;
                      return *(unsigned __int128 *)v1 << 0x40;
                    }
                    *(unsigned long *)&v2[8] = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(0x1092175e4,0x18); // return-dupe
                    *(unsigned long *)v2 = 1;
                    return *(unsigned __int128 *)v2;
                  }
                }
              }
            }
          }
        }
      }
    }
    if (!v8) {
      *(unsigned long *)&v2[8] = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(0x1092175e4,0x18);
      *(unsigned long *)v2 = 1;
      return *(unsigned __int128 *)v2;
    }
  }
  *(unsigned long *)&v1[8] = 0;
  *(unsigned long *)v1 = v5;
  return *(unsigned __int128 *)v1 << 0x40;
}

// Function: __RNvNtCs3D23YHuNlAj_7deltadb13buffer_anchor19write_link_fragment @ 0x1061d1750
void __RNvNtCs3D23YHuNlAj_7deltadb13buffer_anchor19write_link_fragment(struct_1 *a0,unsigned long a1,long *a2) // return-dupe
{
  long v1; // x1 | x21 | x22 | x8
  long v2; // x8
  unsigned long v3; // x8
  unsigned long v4; // x20 | x21 | x22 | x23
  unsigned long v5; // x20 | x21 | x22 | x23
  
  if (a0->field_0x0 == '\x02') {
    v5 = a0->field_0x58;
    if (!(a1 & 1)) {
      v1 = a2[2];
      if (a0->field_0x60 & 1) { // branch-flip
        if ((unsigned long)(*a2 - v1) < 0x10) {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a2,v1,0x10,1,1);
          v1 = a2[2];
        }
        *(char (*)[16])(a2[1] + v1) = *(char (*)[16])a0->field_0x61;
        v1 += 0x10;
      }
      else {
        if ((unsigned long)(*a2 - v1) < 0x14) {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a2,v1,0x14,1,1);
          v1 = a2[2];
        }
        v2 = a2[1];
        *(char (*)[16])(v2 + v1) = *(char (*)[16])a0->field_0x61;
        *(unsigned int *)((char (*)[16])(v2 + v1))[1] = *(unsigned int *)&a0[1].field_0x1[8];
        v1 += 0x14;
      }
      a2[2] = v1;
    }
    if (0x80 <= v5) { // branch-flip
      v1 = a2[2];
      v4 = v5;
      do {
        if (v1 == *a2)
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVechE8grow_oneB7_(a2);
        *(unsigned char *)(a2[1] + v1) = (unsigned char)v4 | 0x80;
        v1 += 1;
        a2[2] = v1;
        v5 = v4 >> 7;
        v3 = v4 >> 0xe;
        v4 = v5;
      } while (v3);
    }
    else {
      v1 = a2[2];
    }
    if (v1 == *a2)
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVechE8grow_oneB7_(a2);
    *(char *)(a2[1] + v1) = v5;
    v1 += 1;
    a2[2] = v1;
    v4 = a0->field_0x50;
    v5 = v4;
    if (v4 > 0x7f) {
      do {
        if (v1 == *a2)
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVechE8grow_oneB7_(a2);
        *(unsigned char *)(a2[1] + v1) = (unsigned char)v5 | 0x80;
        v1 += 1;
        a2[2] = v1;
        v4 = v5 >> 7;
        v3 = v5 >> 0xe;
        v5 = v4;
      } while (v3);
    }
    if (v1 == *a2)
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVechE8grow_oneB7_(a2);
    *(char *)(a2[1] + v1) = v4;
    a2[2] = v1 + 1;
    return;
  }
  return;
}

// Function: __RNvNtCs3D23YHuNlAj_7deltadb13buffer_anchor28decode_compact_link_location @ 0x1061d190c
void __RNvNtCs3D23YHuNlAj_7deltadb13buffer_anchor28decode_compact_link_location(struct_2 *a0,unsigned char *a1,long a2,unsigned long a3) // return-dupe
{
  unsigned char v1; // stack - 0x59 | w2
  unsigned char v2; // w25 | w8
  char v3 [16]; // d0 | q0 | stack - 0x1e8 | stack - 0x1f0 | stack - 0x218 | stack - 0x220 | stack - 0x6d
  char v4 [16]; // q0 | stack - 0x1f0 | stack - 0x80 | stack - 0x88 | stack - 0x8f
  char v5; // stack - 0xf0 | w21
  char v6; // stack - 0x90 | w23 | w9
  unsigned char *v7; // stack - 0x230 | x9
  unsigned char v8; // stack - 0x70 | w3
  char v9; // stack - 0xf0 | w21 | w8
  char *v10; // x0
  unsigned long v11; // stack - 0xe8 | x1 | x22
  unsigned long v12; // x9
  unsigned char *v13; // stack - 0x230 | x9
  long v14; // stack - 0x228 | x10 | x8
  unsigned long v15; // d0 | stack - 0x1f0 | stack - 0x220
  unsigned long v16; // q0 | stack - 0x1e8 | stack - 0x218
  unsigned int v17; // stack - 0x1e0 | stack - 0x210 | stack - 0x7f | w8 | w9
  undefined7 v18; // stack - 0x200 | x8
  unsigned int v19; // stack - 0x1f9 | stack - 0x74 | w10 | w8
  char v20 [16]; // d0 | q0 | stack - 0x1f0 | stack - 0x8f
  unsigned int v21; // stack - 0x1e0 | stack - 0x7f | w10 | w8 | w9
  unsigned long v22; // d1 | stack - 0x1d0 | stack - 0xe0
  unsigned long v23; // q1 | stack - 0x1c8 | stack - 0xd8
  unsigned long v24; // d0 | stack - 0x1c0 | stack - 0xd0
  unsigned long v25; // q0 | stack - 0x1b8 | stack - 0xc8
  unsigned long v26; // d0 | stack - 0x1b0 | stack - 0xc0
  unsigned long v27; // q0 | stack - 0x1a8 | stack - 0xb8
  unsigned long v28; // d1 | stack - 0x1a0 | stack - 0xb0
  unsigned long v29; // q1 | stack - 0x198 | stack - 0xa8
  unsigned long v30; // d0 | stack - 0x190 | stack - 0xa0
  unsigned long v31; // q0 | stack - 0x188 | stack - 0x98
  unsigned int v32; // stack - 0x178 | stack - 0xef | w10 | w8
  undefined3 v33; // stack - 0x174 | stack - 0xeb
  unsigned long v34; // d0 | d1 | stack - 0x170 | stack - 0xe0
  unsigned long v35; // q0 | q1 | stack - 0x168 | stack - 0xd8
  unsigned long v36; // d0 | d1 | stack - 0x160 | stack - 0xd0
  unsigned long v37; // q0 | q1 | stack - 0x158 | stack - 0xc8
  char v38 [16]; // d0 | q0 | q1 | stack - 0x150 | stack - 0xb8 | stack - 0xc0
  char v39 [16]; // d1 | q0 | q1 | stack - 0x140 | stack - 0xa8 | stack - 0xb0
  unsigned long v40; // d0 | d2 | stack - 0x130 | stack - 0xa0
  unsigned long v41; // q0 | q2 | stack - 0x128 | stack - 0x98
  unsigned long v42; // d0 | d1 | stack - 0x120
  unsigned long v43; // stack - 0x118
  unsigned long v44; // d0 | d1 | stack - 0x110
  unsigned long v45; // q0 | q1 | stack - 0x108
  unsigned int v46; // stack - 0xef | stack - 0xf8 | w10 | w9
  undefined3 v47; // stack - 0xeb | stack - 0xf4
  unsigned int v48; // stack - 0x178 | stack - 0xef | stack - 0xf8 | w8 | w9
  undefined3 v49; // stack - 0x174 | stack - 0xeb | stack - 0xf4
  unsigned long v50; // stack - 0xe8 | x0 | x22 | x9
  unsigned long v51; // d0 | d1 | stack - 0x170 | stack - 0x1d0 | stack - 0xe0
  unsigned long v52; // q0 | q1 | stack - 0x168 | stack - 0x1c8 | stack - 0xd8
  unsigned long v53; // d0 | d1 | stack - 0x160 | stack - 0x1c0 | stack - 0xd0
  unsigned long v54; // q0 | q1 | stack - 0x158 | stack - 0x1b8 | stack - 0xc8
  unsigned long v55; // d0 | stack - 0x1b0 | stack - 0xc0
  unsigned long v56; // q0 | stack - 0x1a8 | stack - 0xb8
  unsigned long v57; // d1 | stack - 0x1a0 | stack - 0xb0
  unsigned long v58; // q1 | stack - 0x198 | stack - 0xa8
  unsigned long v59; // d0 | stack - 0x130 | stack - 0x190 | stack - 0xa0
  unsigned long v60; // q0 | stack - 0x128 | stack - 0x188 | stack - 0x98
  char v61; // stack - 0x90 | w23 | w9
  undefined7 v62; // stack - 0x8f
  unsigned long v63; // q0 | q1 | stack - 0x118 | stack - 0x88
  char v64; // stack - 0x80
  unsigned int v65; // stack - 0x1e0 | stack - 0x7f | w8 | w9
  undefined3 v66; // stack - 0x7b
  unsigned int v67; // stack - 0x78
  unsigned int v68; // stack - 0x1f9 | stack - 0x74 | w8
  unsigned char v69; // stack - 0x6f | w4
  char v70; // stack - 0x6e | stack - 0x90 | w23 | w9
  unsigned int v71; // stack - 0x1e0 | stack - 0x210 | stack - 0x5d | stack - 0x7f | w8 | w9
  unsigned char v72; // stack - 0x59 | w2
  char *v73; // sp | stack - 0x58
  
  if (0xffffffffffffffae <= (unsigned long)(a2 - 0x53U)) { // branch-flip
    v2 = *a1;
    if (0x20 <= v2) { // branch-flip
      v10 = &dat_109217692;
      v11 = 0x21;
    }
    else if (0x10 <= v2 || !(v2 & 3)) { // branch-flip
      v72 = v2 >> 3;
      v14 = a2 + -1;
      v7 = &a1[1];
      v8 = v2 >> 1 & 1;
      v69 = v2 & 1;
      v70 = '\x02';
      v73 = &v7;
      __RNCNvNtCs3D23YHuNlAj_7deltadb13buffer_anchor28decode_compact_link_location0B5_(&v9,a3,v72,v8,v2 & 1,(unsigned long)&v8 | 2,&v7);
      v5 = v9;
      if (v9 == '\xff') goto label_1061d19b8;
      v6 = v61;
      v11 = v50;
      v33 = v49;
      v32 = v48;
      v26 = v55;
      v27 = v56;
      v28 = v57;
      v29 = v58;
      v30 = v59;
      v31 = v60;
      v22 = v51;
      v23 = v52;
      v24 = v53;
      v25 = v54;
      *(unsigned long *)&v4[7] = v63;
      memcpy(&v4,&v62,7);
      v4[0xf] = v64;
      v21 = v65;
      v18 = CONCAT43(v67,v66);
      v19 = v68;
      if (v2 >> 2 & 1) { // branch-flip
        if (v14) { // branch-flip
          v14 -= 1;
          v13 = &v7[1];
          v2 = *v7;
          v7 = v13; // branch-flip
          if (0x20 <= v2) {
            v10 = &dat_109217677;
            v11 = 0x1b;
          }
          else {
            v1 = v2 & 3;
            if (v1 > 1) {
              if (v2 >> 2 & 1) { // branch-flip
                if (v9 != '\x02') {
                  v10 = &dat_109217656;
                  v11 = 0x21;
                  goto label_1061d1c40;
                }
                v20[7] = (char)v63;
                memcpy(&v20,&v62,7);
                *(unsigned long *)&v20[8] = SUB168(*(unsigned __int128 *)v4,8);
                v15 = *(unsigned long *)v20;
                v16 = *(unsigned long *)&v20[8];
                v17 = v65;
                v70 = v61;
              }
              else {
label_1061d1b2c:
                v70 = '\x02';
              }
              v69 = 0xf < v2;
              v8 = (v2 & 8) >> 3;
              *(unsigned long *)&v3[8] = v16;
              *(unsigned long *)v3 = v15;
              v71 = v17;
              memcpy(&v20,&v4,0x10);
              v72 = v1;
              v73 = &v7;
              __RNCNvNtCs3D23YHuNlAj_7deltadb13buffer_anchor28decode_compact_link_location0B5_(&v9,a3,v1,(v2 & 8) != 0,v69,(unsigned long)&v8 | 2,&v7);
              if (v9 == '\xff') goto label_1061d19b8;
              v42 = CONCAT71(v62,v61);
              v44 = CONCAT35(v66,CONCAT41(v65,v64));
              v45 = CONCAT44(v68,v67);
              *(unsigned long *)&v38[8] = v56;
              *(unsigned long *)v38 = v55;
              *(unsigned long *)&v39[8] = v58;
              *(unsigned long *)v39 = v57;
              v40 = v59;
              v41 = v60;
              v34 = v51;
              v35 = v52;
              v36 = v53;
              v37 = v54;
              memcpy(&v4,&v20,0x10);
              v47 = v49;
              v46 = v48;
              goto label_1061d1bd0;
            }
            if (4 > v2) goto label_1061d1b2c;
            v10 = &dat_10921761c;
            v11 = 0x1e;
          }
        }
        else {
          v10 = "truncated link location";
          v11 = 0x17;
        }
      }
      else {
        v9 = '\xff';
        v63 = v43;
        v50 = v12;
label_1061d1bd0:
        if (!v14) {
          *(unsigned int *)a0->field_0x1 = v32;
          ((char *)&v32)[3] = (char)((unsigned int)v32 >> 0x18);
          a0->field_0x4 = CONCAT31(v33,((char *)&v32)[3]);
          a0->field_0x30 = v26;
          a0->field_0x38 = v27;
          a0->field_0x40 = v28;
          a0->field_0x48 = v29;
          a0->field_0x50 = v30;
          a0->field_0x58 = v31;
          a0->field_0x10 = v22;
          a0->field_0x18 = v23;
          a0->field_0x20 = v24;
          a0->field_0x28 = v25;
          *(unsigned int *)&a0->field_0x61[0x10] = v21;
          *(unsigned long *)v20 = SUB168(*(unsigned __int128 *)v4,0);
          *(unsigned long *)&v20[8] = SUB168(*(unsigned __int128 *)v4,8);
          *(unsigned long *)a0->field_0x61 = *(unsigned long *)v20;
          *(unsigned long *)&a0->field_0x61[8] = *(unsigned long *)&v20[8];
          a0->field_0x7c = v19;
          *(unsigned long *)&a0->field_0x61[0x14] = CONCAT17((char)v19,v18);
          ((char *)&v46)[3] = (char)((unsigned int)v46 >> 0x18);
          a0->field_0x84 = CONCAT31(v47,((char *)&v46)[3]);
          *(unsigned int *)a0->field_0x81 = v46;
          a0->field_0x90 = v34;
          a0->field_0x98 = v35;
          a0->field_0xa0 = v36;
          a0->field_0xa8 = v37;
          a0->field_0xe0 = v42;
          a0->field_0xe8 = v63;
          a0->field_0xf0 = v44;
          a0->field_0xf8 = v45;
          a0->field_0xc0 = *(unsigned long *)v39;
          a0->field_0xc8 = *(unsigned long *)&v39[8];
          a0->field_0xd0 = v40;
          a0->field_0xd8 = v41;
          a0->field_0xb0 = *(unsigned long *)v38;
          a0->field_0xb8 = *(unsigned long *)&v38[8];
          a0->field_0x0 = v5;
          a0->field_0x8 = v11;
          a0->field_0x60 = v6;
          a0->field_0x80 = v9;
          a0->field_0x88 = v50;
          return;
        }
        v10 = &dat_10921763a;
        v11 = 0x1c;
      }
    }
    else {
      v10 = &dat_1092175fc;
      v11 = 0x20;
    }
  }
  else {
    v10 = &dat_1092176b3;
    v11 = 0x1c;
  }
label_1061d1c40:
  v50 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(v10,v11);
label_1061d19b8:
  a0->field_0x8 = v50;
  a0->field_0x0 = '\xff';
  return;
}

// Function: __RNvNtCs3D23YHuNlAj_7deltadb13buffer_anchor28encode_compact_link_location @ 0x1061d1c58
void __RNvNtCs3D23YHuNlAj_7deltadb13buffer_anchor28encode_compact_link_location(long *a0,unsigned char *a1,unsigned char *a2)
{
  unsigned char v1; // w22
  long v2; // d0 | stack - 0x88 | x8
  char *v3; // stack - 0x80 | x0
  long v4; // stack - 0x78 | x0 | x21
  unsigned int v5; // w10 | w11 | w9
  char v6; // w22
  unsigned int v7; // w10 | w22 | w8 | w9
  bool v8; // w23
  char *v9; // q0 | stack - 0x80 | x0 | x8
  long v10; // stack - 0x78 | x21 | x8
  long v11; // stack - 0x69 | x11 | x8
  long v12; // stack - 0x61 | x10 | x12
  int v13; // stack - 0x59 | w12 | w15
  long v14; // stack - 0x54 | x9
  long v15; // stack - 0x4c | x11 | x8
  int v16; // stack - 0x44 | w13 | w14
  
  v1 = *a1;
  v7 = v1;
  if ((a2) && (!__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&a2[8],&a1[8]))) {
    v4 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(0x1092176cf,0x2a);
    *a0 = -1;
    a0[1] = v4;
    return;
  }
  if (v1) { // branch-flip
    if (v1 == 1) {
      v7 = 8;
      goto label_1061d1ca4;
    }
    v7 = 0x18;
    if (!a1[1])
      v7 = 0x10;
    if (a2)
      v7 |= 4;
    v7 = (v7 | (unsigned int)a1[0x78] << 1 | a1[0x60] & 1) ^ 1;
    v6 = (char)v7;
    v8 = 1;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v3 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(1,1);
    if (!v3) goto label_1061d1e28;
label_1061d1cc8:
    *v3 = v6;
    v2 = 1;
    v10 = 1;
    v9 = v3;
    __RNvNtCs3D23YHuNlAj_7deltadb13buffer_anchor19write_link_fragment(a1,0,&v2);
    if (!a2) goto label_1061d1db4;
    v7 = *a2;
    if (v7 == 2) {
      v5 = 10;
      if (!a2[0x78])
        v5 = 2;
      v7 = v5 | a2[1] | 0x10;
      if (a2[0x60] & 1)
        v7 = v5 | a2[1];
      if (v8) {
        v15 = *(long *)&a2[0x69];
        v14 = *(long *)&a2[0x61];
        v16 = *(int *)&a2[0x71];
        v11 = *(long *)&a1[0x61];
        v12 = *(long *)&a1[0x69];
        v13 = *(int *)&a1[0x71];
        if ((a1[0x60] & 1) == (a2[0x60] & 1)) {
          if (!(a1[0x60] & 1)) goto label_1061d1e34;
          if (v12 == v15 && v11 == v14) goto label_1061d1d78;
        }
      }
    }
  }
  else {
label_1061d1ca4:
    v8 = 0;
    if (a2)
      v7 |= 4;
    v6 = (char)v7;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v3 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(1,1);
    if (v3) goto label_1061d1cc8;
label_1061d1e28:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(1,1);
label_1061d1e34:
    if ((v11 == v14 && v12 == v15) && v13 == v16) {
label_1061d1d78:
      v7 |= 4;
    }
  }
  v4 = v10;
  if (v10 == v2)
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVechE8grow_oneB7_(&v2);
  v9[v4] = v7;
  v10 = v4 + 1;
  __RNvNtCs3D23YHuNlAj_7deltadb13buffer_anchor19write_link_fragment(a2,v7 >> 2 & 1,&v2);
label_1061d1db4:
  *a0 = v2;
  a0[1] = (long)v9;
  a0[2] = v10;
  return;
}

