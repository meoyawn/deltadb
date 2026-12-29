// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::escape_ref_component
// Address: 0x102f2e034; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs22YO9kUvf1T_14worktree_mount20escape_ref_component(long *a0,unsigned char *a1,long a2)
{
  unsigned char v1; // stack - 0x89 | w25
  long v2; // stack - 0x88 | x25
  void *v3; // stack - 0x80 | x26
  unsigned long v4; // stack - 0x78 | x27
  unsigned char v5; // stack - 0x89 | w25
  long v6; // stack - 0x88 | x25
  unsigned char *v7; // stack - 0x70 | x8
  long v8; // d0 | stack - 0xa8 | x1 | x20 | x8
  long v9; // stack - 0xa0 | x0 | x24
  long *v10; // x8
  unsigned char *v11; // x21
  unsigned long v12; // x22
  long v13; // stack - 0x98 | x22
  long v14; // q0 | stack - 0xa0 | x0 | x24
  long v15; // stack - 0x98 | x22 | x8
  void *v16; // stack - 0x80 | x26
  unsigned long v17; // stack - 0x78 | x27
  void *v18; // stack - 0x68
  
  if (0 <= a2) goto label_102f2e06c;
  v12 = 0;
  do {
    a1 = (unsigned char *)__RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v12,a2);
    a0 = v10;
label_102f2e06c:
    if (!a2) {
      v8 = 0;
      v14 = 1;
      v15 = 0;
      goto label_102f2e1b4;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v12 = 1;
    v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1);
  } while (!v9);
  v13 = 0;
  v14 = v9;
  v15 = 0;
  v8 = a2;
  while( true ) {
    v11 = &a1[1];
    v1 = *a1;
    v5 = v1;
    if (((10 <= (unsigned int)v1 - 0x30 && 0x1a <= (v1 & 0xffffffdf) - 0x41) && (v1 != 0x2d)) && (v1 != 0x5f)) {
      v7 = &v5;
      v18 = __RNvXse_NtNtCs8Mbv00yxnRz_4core3fmt3numhNtB7_8LowerHex3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v6,0x107e6a98e,&v7);
      v4 = v17;
      v3 = v16;
      v2 = v6;
      if (v17 <= (unsigned long)(v8 - v13)) { // branch-flip
        if (v17) goto label_102f2e13c;
      }
      else {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(&v8,v13,v17,1,1);
        v13 = v15;
        v9 = v14;
label_102f2e13c:
        memcpy((void *)(v9 + v13),v3,v4);
      }
      v13 += v4;
      v15 = v13;
      if (v2)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v2,1);
    }
    else {
      if (v8 == v13)
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(&v8,v13,1,1,1);
      *(unsigned char *)(v14 + v13) = v1;
      v13 += 1;
      v9 = v14;
      v15 = v13;
    }
    a2 -= 1;
    a1 = v11;
    if (!a2) {
label_102f2e1b4:
      *a0 = v8;
      a0[1] = v14;
      a0[2] = v15;
      return;
    }
  }
}
