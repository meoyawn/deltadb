// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_settings::encrypted_cache::SettingsCache>::new
// Address: 0x104abcfac; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs0_NtCse8sEpx4w0MC_14delta_settings15encrypted_cacheNtB5_13SettingsCache3new(char (*a0)[16],unsigned long a1,unsigned long a2,short *a3,unsigned long a4) // return-dupe x5
{
  unsigned long v1; // x0
  unsigned long *v2; // stack - 0x110 | x1 | x8
  unsigned long *v3; // stack - 0x110 | stack - 0xb8 | x1 | x8
  unsigned long *v4; // stack - 0x110 | stack - 0x168 | x1 | x8
  char v5 [16]; // q0 | stack - 0x88
  unsigned long v6; // d0 | q1 | stack - 0x70 | stack - 0xf8
  char v7; // stack - 0x51
  long *v8; // x0 | x22
  unsigned long *v9; // stack - 0x168 | x1
  short *v10; // x9
  short *v11; // x2 | x21 | x22 | x9
  unsigned long v12; // x10 | x21 | x23 | x3
  unsigned __int128 v13; // x1:x0
  char v14; // stack - 0x108 | stack - 0x160 | w9
  undefined7 v15; // stack - 0x107 | stack - 0x15f
  unsigned long v16; // stack - 0x158 | x1
  char v17; // stack - 0x150 | stack - 0xf8
  unsigned long v18; // q0 | stack - 0x137 | stack - 0xdf
  unsigned long v19; // d0 | stack - 0x12f | stack - 0xd7
  undefined7 v20; // stack - 0x127 | stack - 0xcf
  char v21; // stack - 0x120 | stack - 0xc8
  undefined7 v22; // stack - 0x11f | stack - 0xc7
  unsigned long v23; // q0 | stack - 0x118 | stack - 0xc0
  char v24; // stack - 0x108 | w9
  undefined7 v25; // stack - 0x107
  char v26; // stack - 0x100
  undefined7 v27; // stack - 0xff
  char v28; // stack - 0xf8
  undefined7 v29; // stack - 0xf7
  char v30; // stack - 0xf0
  undefined7 v31; // stack - 0xef
  char v32; // stack - 0xe8
  undefined7 v33; // stack - 0xe7
  unsigned long v34; // q0 | stack - 0xdf
  unsigned long v35; // d0 | stack - 0xd7
  undefined7 v36; // stack - 0xcf
  char v37; // stack - 0xc8
  undefined7 v38; // stack - 0xc7
  unsigned long v39; // q0 | stack - 0xc0
  char v40; // stack - 0x108 | stack - 0xb0 | w9
  undefined7 v41; // stack - 0x107 | stack - 0xaf
  char v42; // stack - 0x100 | stack - 0xa8
  undefined7 v43; // stack - 0xa7 | stack - 0xff
  char v44; // stack - 0xa0 | stack - 0xf8
  unsigned long v45; // stack - 0x98
  char v46; // stack - 0x90 | stack - 0xe8
  undefined7 v47; // stack - 0x8f | stack - 0xe7
  unsigned long v48; // d1 | stack - 0x100 | stack - 0x78 | x8
  unsigned long v49; // d2 | q0 | stack - 0x68 | stack - 0xf0
  unsigned long v50; // q2 | stack - 0x60 | stack - 0xe8 | x8
  
  if (a4 != 2) { // branch-flip
    if (a4 != 1) { // branch-flip
      if (!a4) {
label_104abd1ac:
        ((char *)*a0)[8] = 0;
        *(unsigned long *)*a0 = 0xffffffffffffffff;
        return;
      }
      if (0x10 <= a4) {
        if (__RNvNtNtCs8Mbv00yxnRz_4core5slice6memchr14memchr_aligned(0,a3,a4) != 1) goto label_104abd074;
        goto label_104abd1ac;
      }
    }
    else if (*(char *)a3 == '.') goto label_104abd1ac;
    v11 = a3;
    v12 = a4;
    do {
      v10 = (short *)((long)v11 + 1);
      if (!*(char *)v11) goto label_104abd1ac;
      v12 -= 1;
      v11 = v10;
    } while (v12);
  }
  else if (((*a3 == 0x2e2e) || (!*(char *)a3)) || (!((char *)a3)[1])) goto label_104abd1ac;
label_104abd074:
  v45 = 0;
  v3 = NULL;
  v43 = 0;
  v42 = 0;
  __RNvMCs3N5aYKVk5GD_3urlNtB2_12ParseOptions5parse(&v2,&v3,"https://delta.dev/settings/",0x1b);
  if (v2 == (unsigned long *)0xffffffffffffffff) {
    ((char *)*a0)[8] = 0;
    *(unsigned long *)*a0 = 0xffffffffffffffff;
    return;
  }
  v18 = v34;
  v19 = v35;
  v20 = v36;
  v22 = v38;
  v21 = v37;
  v23 = v39;
  v17 = v28;
  v16 = CONCAT71(v27,v26);
  v15 = v25;
  v4 = v2;
  v14 = v24;
  __RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url17path_segments_mut(&v2,&v4);
  if (v2 != (unsigned long *)0xffffffffffffffff) { // branch-flip
    v42 = v26;
    v41 = v25;
    v44 = v28;
    v43 = v27;
    v45 = CONCAT71(v31,v30);
    v47 = v33;
    v46 = v32;
    v3 = v2;
    v40 = v24;
    __RNvMs_NtCs3N5aYKVk5GD_3url13path_segmentsNtB4_15PathSegmentsMut4push(__RNvMs_NtCs3N5aYKVk5GD_3url13path_segmentsNtB4_15PathSegmentsMut12pop_if_empty(&v3),a3,a4);
    __RNvXNtCs3N5aYKVk5GD_3url13path_segmentsNtB2_15PathSegmentsMutNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v3);
    if (v3)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v41,v40),v3,1);
    v13 = __RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url4path(&v4);
    v8 = SUB168(v13,0);
    if ((10 <= SUB168(v13,8)) && (*v8 == 0x676e69747465732f && *(short *)&v8[1] == 0x2f73)) {
      __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath15to_abs_path_buf(&v2,a1,a2);
      __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(v5,CONCAT71(v25,v24),CONCAT71(v27,v26),(long)v8 + 10,SUB168(v13,8) - 10);
      if (v2)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v25,v24),v2,1);
      v1 = CONCAT71(v15,v14);
      v6 = 0;
      v49 = 1;
      v50 = 0;
      v43 = 0x600000;
      v42 = 0x20;
      v3 = &v6;
      v41 = 0x109879d;
      v40 = 0x78;
      if (__RNvXsi_NtCs8Mbv00yxnRz_4core3fmteNtB5_7Display3fmt(v1,v16,&v3))
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("a Display implementation returned an error unexpectedlyError",0x37,&v7,0x109879cd0,0x109879da8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      v29 = (undefined7)((unsigned long)v6 >> 8);
      v28 = (char)v6;
      v31 = (undefined7)((unsigned long)v49 >> 8);
      v30 = (char)v49;
      v33 = (undefined7)((unsigned long)v50 >> 8);
      v32 = (char)v50;
      v27 = (undefined7)((unsigned long)v48 >> 8);
      v26 = (char)v48;
      *a0 = *(unsigned __int128 *)v5;
      *(unsigned long *)a0[1] = v48;
      *(unsigned long *)&a0[1][8] = v6;
      *(unsigned long *)a0[2] = v49;
      *(unsigned long *)&a0[2][8] = v50;
      v9 = v4;
      if (!v4)
        return;
    }
    else {
      ((char *)*a0)[8] = 0;
      *(unsigned long *)*a0 = 0xffffffffffffffff;
      v9 = v4;
      if (!v4)
        return;
    }
  }
  else {
    ((char *)*a0)[8] = 0;
    *(unsigned long *)*a0 = 0xffffffffffffffff;
    v9 = v4;
    if (!v4)
      return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v15,v14),v9,1);
  return;
}
