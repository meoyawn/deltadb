// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::commit_links::detect_commit_link_at_offset
// Address: 0x1038f8c58; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs5yj3heXl1W2_12delta_common12commit_links28detect_commit_link_at_offset(char *a0,char *a1,unsigned long a2,unsigned long a3) // return-dupe x2
{
  unsigned char *v1; // tmp
  unsigned char v2; // w9
  long v3; // stack - 0x80 | x22
  unsigned long v4; // stack - 0x88 | stack - 0x98 | x1 | x22
  long v5; // stack - 0x80 | x22
  unsigned long *v6; // stack - 0x68 | x8
  char v7; // stack - 0x51
  unsigned long v8; // x1
  char *v9; // x8
  unsigned long v10; // x19 | x2 | x9
  unsigned long v11; // x11 | x20 | x9
  unsigned long v12; // x9
  unsigned long v13; // stack - 0x88 | stack - 0x98 | x1 | x10 | x11 | x19 | x2 | x20 | x22 | x9
  unsigned long v14; // x9
  unsigned long v15; // x1 | x11 | x20 | x9
  unsigned long v16; // stack - 0x78 | x23 | x24
  unsigned __int128 v17; // x1:x0
  void *v18; // stack - 0x90 | x0 | x23
  unsigned long v19; // stack - 0x88 | stack - 0x98 | x22
  unsigned long v20; // stack - 0x78 | x23
  unsigned long v21; // stack - 0x70
  void *v22; // stack - 0x60
  
  if ((a2 <= a3) || (10 <= (unsigned int)(unsigned char)a1[a3] - 0x30 && 6 <= ((unsigned char)a1[a3] & 0xffffffdf) - 0x41)) {
label_1038f8dd8:
    *a0 = 0xff;
    return;
  }
  v13 = a3;
  do {
    v10 = v13;
    if (!v10) break;
    v13 = v10 - 1;
  } while ((unsigned int)(unsigned char)a1[v10 - 1] - 0x30 <= 9 || ((unsigned char)a1[v10 - 1] & 0xffffffdf) - 0x41 <= 5);
  v13 = a3 + 1;
  v15 = a2;
  if (a2 <= v13)
    v15 = a3 + 1;
  do {
    v11 = v13;
    v13 = v15;
    if (a2 <= v11) goto label_1038f8d0c;
    v13 = v11 + 1;
  } while ((unsigned int)(unsigned char)a1[v11] - 0x30 <= 9 || ((unsigned char)a1[v11] & 0xffffffdf) - 0x41 <= 5);
  v15 = v11;
  v13 = v11;
label_1038f8d0c:
  if (v10) {
    v12 = v10 - 1;
    if (a2 <= v12) {
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v12,a2,s_1097517c0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v2 = a1[v10 - 1];
    if ((v2 == 0x5f || (unsigned int)v2 - 0x30 <= 9) || (v2 & 0xffffffdf) - 0x41 <= 0x19) goto label_1038f8dd8;
  }
  if (v11 < a2) {
    v2 = a1[v15];
    if ((v2 == 0x5f || (unsigned int)v2 - 0x30 <= 9) || (v2 & 0xffffffdf) - 0x41 <= 0x19) goto label_1038f8dd8;
  }
  if ((((v10 <= v15) && (v15 <= a2)) && ((!v10 || ('\xc0' <= a1[v10])))) && ((v15 == a2 || ('\xc0' <= a1[v15])))) {
    if ((v13 - v10) - 7 <= 0x21) {
      v13 = v10;
      do {
        if (v15 == v13) {
          if ((a2 != v10) && (((v10 && (a1[v10] <= '\xbf')) || ((v15 != a2 && (a1[v15] <= '\xbf')))))) {
            __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a1,a2,v10,v15,s_1097517a8); // return-dupe
            a2 = v8;
            v12 = v14;
            __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v12,a2,s_1097517c0);
          }
          v13 = v15 - v10;
          if (0 <= (long)v13) goto label_1038f8e40;
          v16 = 0;
          goto label_1038f8e34;
        }
        v1 = (unsigned char *)&a1[v13];
        v13 += 1;
      } while (0xfffffff5 < (unsigned int)*v1 - 0x3a || 0xfffffffa <= (*v1 & 0xffffffdf) - 0x47);
    }
    goto label_1038f8dd8;
  }
  __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a1,a2,v10,v15,s_1097517d8);
  goto label_1038f8f18;
  while( true ) {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v16 = 1;
    v18 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v13,1);
    if (v18) break;
label_1038f8e34:
    a1 = (char *)__RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v16,v13);
    a0 = v9;
label_1038f8e40:
    if (v15 == v10) {
      v18 = (void *)0x1;
      goto label_1038f8e80;
    }
  }
  memcpy(v18,&a1[v10],v13);
label_1038f8e80:
  v5 = 0;
  v20 = 1;
  v21 = 0;
  v6 = &v4;
  v22 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v4 = v13;
  v19 = v13;
  if (!__RNvNtCs8Mbv00yxnRz_4core3fmt5write(&v5,0x109751908,0x1093b777f,&v6)) {
    v16 = v20;
    v3 = v5;
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0,v20,v21);
    if (v3)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,v3,1);
    *(unsigned long *)&a0[0x18] = v10;
    *(unsigned long *)&a0[0x20] = v15;
    if (!v4)
      return;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,v4,1);
    return;
  }
label_1038f8f18:
  v17 = __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("a Display implementation returned an error unexpectedlyError",0x37,&v7,0x109751678,0x109751938);
  a2 = SUB168(v17,8);
  a1 = SUB168(v17,0);
  __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a1,a2,v10,v15,s_1097517a8);
  a2 = v8;
  v12 = v14;
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v12,a2,s_1097517c0);
}
