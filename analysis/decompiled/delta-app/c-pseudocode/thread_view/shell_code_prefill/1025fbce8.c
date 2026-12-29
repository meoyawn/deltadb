// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::shell_code_prefill
// Address: 0x1025fbce8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs8IpwkmZUuEM_11thread_view18shell_code_prefill(unsigned long *a0,unsigned char *a1,unsigned char *a2) // return-dupe x3
{
  unsigned char v1; // w8
  unsigned char v2; // w10
  unsigned char v3; // w12 | w9
  unsigned int v4; // w12
  bool v5; // cy | tmpcy | tmpzr | w10 | w11 | w12 | zr
  unsigned char *v6; // d0 | stack - 0x80 | x1
  unsigned char *v7; // sp | stack - 0x68 | x8 | x9
  long v8; // x0
  void *v9; // x0 | x23
  unsigned int v10; // w10 | w12 | w8
  unsigned char *v11; // x8
  unsigned char *v12; // x1 | x20 | x22 | x8 | x9
  unsigned char *v13; // stack - 0x68 | x1 | x11 | x2 | x20 | x21 | x8 | x9
  unsigned char *v14; // stack - 0x68 | x11 | x2 | x21 | x24 | x26 | x9
  long v15; // stack - 0x58 | x22
  unsigned long v16; // x1 | x23
  unsigned char *v17; // x24 | x26
  unsigned __int128 v18; // x1:x0
  long v19; // q0 | stack - 0x78
  long v20; // stack - 0x70 | x8
  void *v21; // stack - 0x60 | x8
  long v22; // stack - 0x58 | x1 | x22
  
  v13 = a1;
  do {
    if (v13 == &a1[(long)a2]) goto label_1025fbdc8;
    v14 = &v13[1];
    v10 = *v13;
    if ((char)*v13 <= '\xff') {
      if (0xe0 <= v10) { // branch-flip
        v4 = v13[2] & 0x3f | (v13[1] & 0x3f) << 6;
        if (0xf0 <= v10) { // branch-flip
          v14 = &v13[4];
          v10 = v13[3] & 0x3f | v4 << 6 | (v10 & 7) << 0x12;
        }
        else {
          v14 = &v13[3];
          v10 = v4 | (v10 & 0x1f) << 0xc;
        }
      }
      else {
        v14 = &v13[2];
        v10 = v13[1] & 0x3f | (v10 & 0x1f) << 6;
      }
    }
    v5 = v10 != 10;
    if (0x20 <= v10)
      v5 = v10 - 0x7f <= 0x20;
    v13 = v14;
  } while (!v5);
label_1025fbe2c:
  *a0 = 0xffffffffffffffff;
  return;
  while( true ) {
    v14 = &a1[(long)&v13[-1]];
    v1 = *v14;
    v10 = (unsigned int)(char)v1;
    if ((char)v1 <= -1) {
      v14 = &a1[(long)&v13[-2]];
      v2 = *v14;
      if (-0x40 <= (char)v2) // branch-flip
        v10 = (int)(char)v2 & 0x1f;
      else {
        v14 = &a1[(long)&v13[-3]];
        v3 = *v14;
        if ('\xc0' <= (char)v3) // branch-flip
          v10 = (int)(char)v3 & 0xf;
        else {
          v14 = &a1[(long)&v13[-4]];
          v10 = v3 & 0x3f | (*v14 & 7) << 6;
        }
        v10 = v2 & 0x3f | v10 << 6;
      }
      v10 = (int)(char)v1 & 0x3fU | v10 << 6;
    }
    a2 = &v14[-(long)a1];
    if (v10 != 10) break;
label_1025fbdc8:
    v13 = a2;
    if (!v13) goto label_1025fbe2c;
  }
  if (0x10 <= v13) { // branch-flip
    if (__RNvNtNtCs8Mbv00yxnRz_4core5slice6memchr14memchr_aligned(10,a1,v13) != 1) goto label_1025fc044;
label_1025fbe90:
    if ((long)v13 < 0) goto label_1025fc048;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v15 = 1;
    v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v13,1);
    if (v8) {
      v15 = 0;
      v14 = NULL;
      v21 = (void *)v8;
      v22 = 0;
      v7 = (unsigned char **)v13;
      v17 = v14;
      do {
        while( true ) {
          while( true ) {
            if (0x10 <= (unsigned long)(v13 - v14)) { // branch-flip
              v18 = __RNvNtNtCs8Mbv00yxnRz_4core5slice6memchr14memchr_aligned(0x27,&a1[(long)v14],v13 - v14);
              v16 = SUB168(v18,8);
              if (SUB168(v18,0) != 1) goto label_1025fc058;
            }
            else {
              v16 = 0;
              if (v13 == v14) goto label_1025fc058;
              while (a1[(long)&v14[v16]] != 0x27) {
                v16 += 1;
                if (v13 - v14 == v16) goto label_1025fc058;
              }
            }
            v12 = &v14[v16];
            v14 = &v12[1];
            if ((v12 < v13) && (a1[(long)v12] == 0x27)) break;
            if (v13 < v14) goto label_1025fc058;
          }
          v16 = v12 - v17;
          if ((unsigned long)((long)v7 - v15) < v16) break;
          if (v12 == v17) goto label_1025fbf88;
label_1025fbfe8:
          memcpy((void *)((long)v21 + v15),&a1[(long)v17],v16);
          v22 = v15 + v16;
          if (4 > (unsigned long)((long)v7 - v22)) goto label_1025fc014;
label_1025fbfa0:
          *(unsigned int *)((long)v21 + v22) = 0x27275c27;
          v15 = v22 + 4;
          v22 = v15;
          v17 = v14;
          if (v13 < v14) goto label_1025fc05c;
        }
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8IpwkmZUuEM_11thread_view(&v7,v15,v12 - v17,1,1);
        v15 = v22;
        if (v12 != v17) goto label_1025fbfe8;
label_1025fbf88:
        v22 = v15 + v16;
        if ((unsigned long)((long)v7 - v22) > 3) goto label_1025fbfa0;
label_1025fc014:
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8IpwkmZUuEM_11thread_view(&v7,v22,4,1,1);
        *(unsigned int *)((long)v21 + v22) = 0x27275c27;
        v15 = v22 + 4;
        v22 = v15;
        v17 = v14;
      } while (v14 <= v13);
      goto label_1025fc05c;
    }
  }
  else {
    v12 = a1;
    v14 = v13;
    do {
      v11 = &v12[1];
      if (*v12 == 10) goto label_1025fbe90;
      v14 = &v14[-1];
      v12 = v11;
    } while (v14);
label_1025fc044:
    if (0 <= (long)v13) { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v15 = 1;
      v9 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v13,1);
      if (v9) {
        memcpy(v9,a1,(unsigned long)v13);
        *a0 = (unsigned long)v13;
        a0[1] = (unsigned long)v9;
        a0[2] = (unsigned long)v13;
        return;
      }
    }
    else {
label_1025fc048:
      v15 = 0;
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v15,v13);
label_1025fc058:
  v14 = v17;
label_1025fc05c:
  v16 = v13 - v14;
  if ((unsigned long)((long)v7 - v15) < v16) {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8IpwkmZUuEM_11thread_view(&v7,v15,v13 - v14,1,1);
    v15 = v22;
  }
  if (v13 != v14)
    memcpy((void *)((long)v21 + v15),&a1[(long)v14],v16);
  v20 = v15 + v16;
  v6 = (unsigned char *)v7;
  v19 = (long)v21;
  v21 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v7 = &v6;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x1093977cc,&v7);
  if (v6) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v6,1);
    return;
  }
  return;
}
