// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::message_preview::message_preview
// Address: 0x103a068d8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs5yj3heXl1W2_12delta_common15message_preview15message_preview(unsigned long *a0,unsigned long a1,unsigned long a2,unsigned long a3,unsigned long a4,unsigned long a5) // return-dupe x2
{
  unsigned char *v1; // x22 | x8
  unsigned char *v2; // x19
  unsigned int v3; // w28 | w9
  unsigned long v4; // x8
  unsigned long v5; // x2 | x8
  unsigned int v6; // w9
  unsigned char v7; // tmp
  unsigned long v8; // x8
  char v9; // w9
  char v10 [440]; // stack - 0x3d8
  char v11 [448]; // stack - 0x220
  long v12; // stack - 0x3f0 | x1 | x8
  void *v13; // x0 | x22
  void *v14; // x0 | x24
  long v15; // stack - 0x3e8 | x1 | x20 | x24
  char v16; // w19
  unsigned char *v17; // x0 | x22 | x8
  long v18; // stack - 0x3e0 | x23
  unsigned long v19; // x23
  long v20; // stack - 0x3e8 | x20 | x24
  unsigned long v21; // x25
  unsigned long v22; // x1 | x21 | x27
  unsigned __int128 v23; // x1:x0
  long v24; // stack - 0x3e8 | x20 | x24
  long v25; // stack - 0x3e0 | x23
  
  v12 = 0;
  v24 = 1;
  v25 = 0;
  __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot15chunks_in_range(v10);
  memcpy(v11,v10,0x1b8);
  v23 = __RNvXsc_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_15RopeSliceChunksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextCs5yj3heXl1W2_12delta_common(v11);
  v15 = SUB168(v23,8);
  v17 = SUB168(v23,0);
  if (!v17) goto label_103a06cfc;
  v18 = 0;
  v22 = 0;
  v21 = 0;
  v20 = 1;
  do {
    v2 = &v17[v15];
    while (v17 != v2) {
      v3 = *v17;
      v1 = &v17[1]; // branch-flip
      if ('\0' <= (char)*v17) {
label_103a069a8:
        v17 = v1;
        if (v3 != 10) goto label_103a06b6c;
label_103a06a54:
        if (!SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs5yj3heXl1W2_12delta_common(v20,v18),8)) {
          do {
            v25 = 0;
            if (v17 == v2) {
              v18 = 0;
              v22 = 0;
              goto label_103a06c98;
            }
            v3 = *v17;
            v1 = &v17[1];
            if ((char)*v17 <= '\xff') {
              if (0xe0 <= v3) { // branch-flip
                v6 = v17[2] & 0x3f | (v17[1] & 0x3f) << 6;
                if (0xf0 <= v3) { // branch-flip
                  v3 = v17[3] & 0x3f | v6 << 6 | (v3 & 7) << 0x12;
                  v1 = &v17[4];
                }
                else {
                  v3 = v6 | (v3 & 0x1f) << 0xc;
                  v1 = &v17[3];
                }
              }
              else {
                v3 = v17[1] & 0x3f | (v3 & 0x1f) << 6;
                v1 = &v17[2];
              }
            }
            v17 = v1;
            if (v3 != 10) {
              v18 = 0;
              v22 = 0;
              goto label_103a06b6c;
            }
          } while (!SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs5yj3heXl1W2_12delta_common(v20,0),8));
          v18 = 0;
          v22 = 0;
        }
        if (a4 <= v21 + 1U) goto label_103a06ca8;
        v21 += 1;
        if (v12 == v18)
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs5yj3heXl1W2_12delta_common(&v12,v18,1,1,1);
        *(char *)(v24 + v18) = 10;
        v18 += 1;
        v20 = v24;
        v15 = v24;
      }
      else {
        v1 = &v17[1];
        if (0xe0 <= v3) { // branch-flip
          v6 = v17[2] & 0x3f | (*v1 & 0x3f) << 6;
          if (0xf0 <= v3) {
            v3 = v17[3] & 0x3f | v6 << 6 | (v3 & 7) << 0x12;
            v1 = &v17[4];
            goto label_103a069a8;
          }
          v17 = &v17[3];
          v3 = v6 | (v3 & 0x1f) << 0xc;
        }
        else {
          v17 = &v17[2];
          v3 = *v1 & 0x3f | (v3 & 0x1f) << 6;
        }
        if (v3 == 10) goto label_103a06a54;
label_103a06b6c:
        if (0x80 <= v3) { // branch-flip
          v4 = 3;
          if (0x10000 <= v3)
            v4 = 4;
          v5 = 2;
          if (0x800 <= v3)
            v5 = v4;
          v15 = v24;
          if ((unsigned long)(v12 - v18) < v5) {
            __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs5yj3heXl1W2_12delta_common(&v12,v18,v5,1,1);
            v20 = v24;
            v15 = v24;
          }
          v9 = (char)v3 & 0x3fU | 0x80;
          v8 = v20 + v18;
          if (0x800 <= v3) { // branch-flip
            v7 = (unsigned char)(v3 >> 6) & 0x3f | 0x80;
            if (v3 >> 0x10) { // branch-flip
              *(unsigned char *)v8 = (unsigned char)(v3 >> 0x12) | 0xf0;
              *(unsigned char *)(v8 + 1) = (unsigned char)(v3 >> 0xc) & 0x3f | 0x80;
              *(unsigned char *)(v8 + 2) = v7;
              *(char *)(v8 + 3) = v9;
              v18 += 4;
            }
            else {
              *(unsigned char *)v8 = (unsigned char)(v3 >> 0xc) | 0xe0;
              *(unsigned char *)(v8 + 1) = v7;
              *(char *)(v8 + 2) = v9;
              v18 += 3;
            }
          }
          else {
            *(unsigned char *)v8 = (unsigned char)(v3 >> 6) | 0xc0;
            *(char *)(v8 + 1) = v9;
            v18 += 2;
          }
        }
        else {
          if (v12 == v18)
            __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs5yj3heXl1W2_12delta_common(&v12,v18,1,1,1);
          *(char *)(v24 + v18) = v3;
          v18 += 1;
          v20 = v24;
          v15 = v24;
        }
      }
      v22 += 1;
      v24 = v15;
      v25 = v18;
      if (a5 <= v22) {
        v16 = 1;
        v23 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs5yj3heXl1W2_12delta_common(v15,v18);
        v22 = SUB168(v23,8);
        v13 = SUB168(v23,0);
        goto label_103a06cc0;
      }
    }
label_103a06c98:
    v23 = __RNvXsc_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_15RopeSliceChunksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextCs5yj3heXl1W2_12delta_common(v11);
    v15 = SUB168(v23,8);
    v17 = SUB168(v23,0);
  } while (v17);
label_103a06ca8:
  v15 = v24;
  v16 = 0;
  v23 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs5yj3heXl1W2_12delta_common(v24,v18);
  v22 = SUB168(v23,8);
  v13 = SUB168(v23,0);
label_103a06cc0:
  while( true ) {
    if (!v22) {
      *a0 = 0xffffffffffffffff;
      if (!v12)
        return;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v12,1); // return-dupe
      return;
    }
    if (0 <= (long)v22) { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v19 = 1;
      v14 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v22,1);
      if (v14) {
        memcpy(v14,v13,v22);
        *a0 = v22;
        a0[1] = (unsigned long)v14;
        a0[2] = v22;
        *(char *)&a0[3] = v16;
        if (!v12)
          return;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v12,1);
        return;
      }
    }
    else {
      v19 = 0;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v19,v22);
label_103a06cfc:
    v15 = v24;
    v16 = 0;
    v23 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs5yj3heXl1W2_12delta_common(v24,0);
    v22 = SUB168(v23,8);
    v13 = SUB168(v23,0);
  }
}
