// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::error_redaction::path_end
// Address: 0x103b52e2c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned char * __RNvNtCs5yj3heXl1W2_12delta_common15error_redaction8path_end(long a0,unsigned char *a1,unsigned char *a2,unsigned int a3)
{
  unsigned char *v1; // x25
  unsigned char *v2; // x12 | x2
  long v3; // x12
  long v4; // x12
  unsigned char v5; // w11 | w9
  unsigned int v6; // w10 | w14
  bool v7; // tmp
  long v8; // stack - 0x88 | x11 | x23 | x8
  bool v9; // tmp
  long v10; // stack - 0x98 | x8
  unsigned char *v11; // stack - 0x80 | x19 | x8
  long v12; // stack - 0x78 | x0 | x21
  char v13; // tmpzr | zr
  int v14; // w0 | w13
  unsigned int v15; // w10 | w13
  unsigned char *v16; // stack - 0x70 | stack - 0x80 | x1 | x10 | x19 | x2 | x20 | x27 | x8
  unsigned long v17; // x10
  unsigned char *v18; // x25
  unsigned char *v19; // x10 | x27
  unsigned int v20; // w11 | w12 | w28 | w9
  unsigned int v21; // w12 | w28
  long v22; // stack - 0x90 | x12 | x8
  long v23; // stack - 0x88 | x11 | x23 | x8
  unsigned char *v24; // stack - 0x70 | x1 | x19 | x20
  unsigned char **v25; // stack - 0x68 | x8
  
  v10 = 0;
  v22 = 4;
  v23 = 0;
  if (a2) {
    v13 = a2 == a1;
    if (a1 <= a2) goto label_103b52e9c;
    v13 = a2[a0] == 0xc0;
    if ((char)a2[a0] <= '\xbf') {
      do {
        __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a0,a1,a2,a1,0x109767508);
label_103b52e9c:
        ;
      } while (!(bool)v13);
    }
  }
  v16 = a2;
  if (a2 == a1) {
label_103b533a0:
    if (v10)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,v10 << 2,4);
    return v16;
  }
  v7 = 0;
  v19 = &a2[a0];
  v18 = NULL;
  v20 = 0xffffffff;
label_103b52ef4:
  v8 = v23;
  v16 = &v19[1];
  v21 = *v19;
  if ('\0' <= (char)*v19) { // branch-flip
    v1 = &v16[v18 - v19];
    v2 = &(&v18[(long)a2])[1];
    v19 = v16;
  }
  else {
    if (0xe0 <= v21) { // branch-flip
      v15 = v19[2] & 0x3f | (v19[1] & 0x3f) << 6;
      if (0xf0 <= v21) { // branch-flip
        v16 = &v19[4];
        v21 = v19[3] & 0x3f | v15 << 6 | (v21 & 7) << 0x12;
      }
      else {
        v16 = &v19[3];
        v21 = v15 | (v21 & 0x1f) << 0xc;
      }
    }
    else {
      v16 = &v19[2];
      v21 = v19[1] & 0x3f | (v21 & 0x1f) << 6;
    }
    v1 = &v16[v18 - v19];
    v3 = 3;
    if (0x10000 <= v21)
      v3 = 4;
    v4 = 2;
    if (0x800 <= v21)
      v4 = v3;
    if (v21 <= 0x7f)
      v4 = 1;
    v2 = &(&v18[(long)a2])[v4];
    v19 = v16;
  }
  if (v2) {
    v11 = &v18[(long)a2];
    if (a1 <= v2) { // branch-flip
      if (v2 != a1) {
        __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a0,a1,v2,a1,0x109767520); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
      }
    }
    else if ((char)v2[a0] <= '\xbf')
      __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a0,a1,v2,a1,0x109767520);
  }
  v11 = &v18[(long)a2];
  if (v2 == a1) {
    v17 = 0xffffffff;
label_103b53070:
    if (a3 == 0xffffffff) goto label_103b52fe8;
label_103b53074:
    if (v21 == a3 && !v7) goto label_103b53398;
    goto label_103b53084;
  }
  v2 = &v2[a0];
  v15 = *v2;
  v17 = v15;
  if ('\0' <= (char)*v2) goto label_103b53070;
  if (0xe0 <= v15) { // branch-flip
    v6 = v2[2] & 0x3f | (v2[1] & 0x3f) << 6;
    if (0xf0 <= v15) {
      v17 = v2[3] & 0x3f | v6 << 6 | (v15 & 7) << 0x12;
      goto label_103b53070;
    }
    v6 |= (v15 & 0x1f) << 0xc;
  }
  else {
    v6 = v2[1] & 0x3f | (v15 & 0x1f) << 6;
  }
  v17 = v6;
  if (a3 != 0xffffffff) goto label_103b53074;
label_103b52fe8:
  v14 = 0x28;
  v15 = v17;
  v9 = 0;
  switch(v21) {
    case 10:
    case 0xd:
      break;
    case 0xb:
    case 0xc:
    case 0xe:
    case 0xf:
    case 0x10:
    case 0x11:
    case 0x12:
    case 0x13:
    case 0x14:
    case 0x15:
    case 0x16:
    case 0x17:
    case 0x18:
    case 0x19:
    case 0x1a:
    case 0x1b:
    case 0x1c:
    case 0x1d:
    case 0x1e:
    case 0x1f:
    case 0x20:
    case 0x21:
    case 0x23:
    case 0x24:
    case 0x25:
    case 0x26:
    case 0x2a:
    case 0x2b:
    case 0x2c:
    case 0x2d:
    case 0x2e:
    case 0x2f:
    case 0x30:
    case 0x31:
    case 0x32:
    case 0x33:
    case 0x34:
    case 0x35:
    case 0x36:
    case 0x37:
    case 0x38:
    case 0x39:
    case 0x3b:
    case 0x3c:
    case 0x3d:
    case 0x3f:
    case 0x40:
    case 0x41:
    case 0x42:
    case 0x43:
    case 0x44:
    case 0x45:
    case 0x46:
    case 0x47:
    case 0x48:
    case 0x49:
    case 0x4a:
    case 0x4b:
    case 0x4c:
    case 0x4d:
    case 0x4e:
    case 0x4f:
    case 0x50:
    case 0x51:
    case 0x52:
    case 0x53:
    case 0x54:
    case 0x55:
    case 0x56:
    case 0x57:
    case 0x58:
    case 0x59:
    case 0x5a:
    case 0x5e:
    case 0x5f:
      goto label_103b52ee8;
    case 0x22:
    case 0x60:
label_103b52ee0:
      if (!v7) goto label_103b53398;
      goto label_103b52ee4;
    case 0x27:
      if (v7) goto label_103b52ee4;
      if (((v15 != 0xffffffff) && (v15 != 0x20)) && (5 <= v15 - 9)) {
        if (0x85 <= v15) {
          v20 = v15 >> 8;
          if (0x20 <= v20) { // branch-flip
            if (v20 == 0x20) {
              v5 = (unsigned char)WHITESPACE_MAP[v17 & 0xff] >> 1;
              goto label_103b53394;
            }
            if (v20 == 0x30) {
              if (v15 != 0x3000) goto label_103b52ee4;
              goto label_103b53398;
            }
          }
          else if (v20) { // branch-flip
            if (v20 == 0x16) {
              if (v15 != 0x1680) goto label_103b52ee4;
              goto label_103b53398;
            }
          }
          else {
            v5 = (unsigned char)WHITESPACE_MAP[v17 & 0xff];
label_103b53394:
            if (v5 & 1) goto label_103b53398;
          }
        }
        v9 = 0;
        if ((0x34 < v15 - 0x29) || (!(1L << (v15 - 0x29 & 0x3fUL) & 0x10000000000009U))) goto label_103b52ee8;
      }
      break;
    case 0x28:
    case 0x5b:
      if (v23 == v10)
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVeccE8grow_oneCs3Y9O23Z6fDg_9gix_utils(&v10);
      *(unsigned int *)(v22 + v8 * 4) = v21;
      v23 = v8 + 1;
      v9 = 0;
      goto label_103b52ee8;
    case 0x29:
      goto label_103b531d0;
    case 0x3a:
      if (((v15 != 0xffffffff) && (v15 != 0x20)) && (5 <= v15 - 9)) {
        if (0x85 <= v15) {
          v20 = v15 >> 8;
          if (0x20 <= v20) { // branch-flip
            if (v20 == 0x20) {
              v5 = (unsigned char)WHITESPACE_MAP[v17 & 0xff] >> 1;
              goto label_103b53364;
            }
            if ((v20 == 0x30) && (v15 == 0x3000)) goto label_103b53398;
          }
          else if (v20) { // branch-flip
            if ((v20 == 0x16) && (v15 == 0x1680)) goto label_103b53398;
          }
          else {
            v5 = (unsigned char)WHITESPACE_MAP[v17 & 0xff];
label_103b53364:
            if (v5 & 1) goto label_103b53398;
          }
        }
        v25 = &v11;
        v12 = a0;
        v24 = a1;
        v14 = __RINvMs2_NtNtCs82bWklYMk3w_3std6thread5localINtB6_8LocalKeyINtNtNtCs8Mbv00yxnRz_4core4cell4lazy8LazyCellNtNtNtCs678bS8kaJWH_5regex5regex6string5RegexEE4withNCNvNtCs5yj3heXl1W2_12delta_common15error_redaction8path_end0bEB2z_(0x109767538,&v12);
        v16 = v11;
        if (!v14) {
          v9 = 0;
          goto label_103b52ee8;
        }
        goto label_103b533a0;
      }
      break;
    case 0x3e:
      if (v20 == 0x2d) goto label_103b52ee4;
      break;
    case 0x5c:
      goto label_103b5308c;
    case 0x5d:
      v14 = 0x5b;
label_103b531d0:
      if ((v23) && (*(int *)(v22 + (v23 + -1) * 4) == v14)) {
        v23 -= 1;
label_103b53084:
        if (v21 != 0x5c) { // branch-flip
label_103b52ee4:
          v9 = 0;
        }
        else {
label_103b5308c:
          v9 = (bool)(v7 ^ 1);
        }
        goto label_103b52ee8;
      }
      if (((v15 != 0xffffffff) && (v15 != 0x20)) && (5 <= v15 - 9)) {
        if (0x85 <= v15) {
          v20 = v15 >> 8;
          if (0x20 <= v20) { // branch-flip
            if (v20 == 0x20) {
              v5 = (unsigned char)WHITESPACE_MAP[v17 & 0xff] >> 1;
              goto label_103b53318;
            }
            if (v20 == 0x30) {
              if (v15 != 0x3000) goto label_103b53084;
              goto label_103b53398;
            }
          }
          else if (v20) { // branch-flip
            if (v20 == 0x16) {
              if (v15 != 0x1680) goto label_103b53084;
              goto label_103b53398;
            }
          }
          else {
            v5 = (unsigned char)WHITESPACE_MAP[v17 & 0xff];
label_103b53318:
            if (v5 & 1) goto label_103b53398;
          }
        }
        if ((0x3b < v15) || (!(1L << (v17 & 0x3f) & 0xc00500000000000U))) goto label_103b53084;
      }
      break;
    default:
      if ((v21 == 0x2019) || (v21 == 0x201d)) goto label_103b52ee0;
label_103b52ee8:
      v7 = v9;
      v18 = v1;
      v20 = v21;
      v16 = a1;
      if (v19 == &a1[a0]) goto label_103b533a0;
      goto label_103b52ef4;
    
  }
label_103b53398:
  v16 = v11;
  goto label_103b533a0;
}
