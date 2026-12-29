// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::worktree_file_assets::WorktreeFileAssets>::new
// Address: 0x1005ba65c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCs8hsSsqM5tuH_9delta_app20worktree_file_assetsNtB2_18WorktreeFileAssets3new(struct_46 *a0,unsigned long *a1,unsigned long *a2,unsigned long a3,unsigned long a4,unsigned long a5,unsigned long a6)
{
  long v1; // x1 | x23
  void *v2; // x0 | x26 | x8
  char v3 [16]; // q2 | ram 0x109519ef0 | stack - 0xa0
  unsigned long v4; // d0 | stack - 0x78
  void *v5; // x0 | x25
  char (*v6)[16]; // x0 | x26
  unsigned long *v7; // x0
  unsigned long v8; // d0 | q0 | x27 | x8
  char v9 [16]; // d0 | q0
  unsigned long v10; // d2 | q0
  unsigned long v11; // d1 | q1
  unsigned long v12; // q1
  unsigned long v13; // d2 | q2
  unsigned long v14; // q2
  char v15 [16]; // q1 | ram 0x109519ee0 | stack - 0x90 | x1:x0
  unsigned long v16; // d0 | stack - 0xa0
  unsigned long v17; // q0 | stack - 0x98
  unsigned long v18; // d1 | stack - 0x90
  unsigned long v19; // q1 | stack - 0x88
  unsigned long v20; // q0 | stack - 0x70
  unsigned long v21; // stack - 0x68 | x8
  
  v15 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath6parent(a5,a6);
  if (SUB168(v15,0)) // branch-flip
    __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath15to_rel_path_buf(&v4,SUB168(v15,0),SUB168(v15,8));
  else {
    v4 = 0;
    v20 = 1;
    v21 = 0;
  }
  v15 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath9file_stem(a5,a6);
  v5 = SUB168(v15,0);
  v1 = 5;
  if (v5)
    v1 = SUB168(v15,8);
  v2 = &dat_107753e32;
  if (v5)
    v2 = v5;
  if (0 <= v1) goto label_1005ba6f8;
  v8 = 0;
  while( true ) {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v8,v1);
label_1005ba6f8:
    if (!v1) break;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v8 = 1;
    v5 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v1,1);
    if (v5) {
      memcpy(v5,v2,v1);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v6 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8);
      v15 = dat_109519ee0;
      v3 = dat_109519ef0;
label_1005ba834:
      if (v6) { // branch-flip
        dat_109519ee0 = v15;
        dat_109519ef0 = v3;
        *(unsigned long *)&v9[8] = 1;
        *(unsigned long *)v9 = 1;
        *v6 = *(unsigned __int128 *)v9;
        v6[1] = v15;
        v6[2] = v3;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v7 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x68,8);
        if (v7) {
          *v7 = 1;
          v7[1] = 1;
          v7[2] = 0;
          v7[3] = (unsigned long)v6;
          v7[4] = 0;
          v16 = SUB168(v3,0);
          v17 = SUB168(v3,8);
          v18 = SUB168(v15,0);
          v19 = SUB168(v15,8);
          v7[5] = v18;
          v7[6] = v19;
          v7[7] = v16;
          v7[8] = v17;
          v7[10] = 0;
          v7[0xb] = 0;
          v7[9] = 0;
          a0->field_0x60 = a1[6];
          v11 = a1[3];
          v8 = a1[4];
          v10 = a1[5];
          a0->field_0x40 = a1[2];
          a0->field_0x48 = v11;
          a0->field_0x50 = v8;
          a0->field_0x58 = v10;
          v8 = a1[1];
          a0->field_0x30 = *a1;
          a0->field_0x38 = v8;
          v11 = a2[4];
          v12 = a2[5];
          v8 = a2[7];
          a0->field_0x98 = a2[6];
          a0->field_0xa0 = v8;
          v8 = a2[9];
          v10 = a2[10];
          v13 = a2[0xb];
          a0->field_0xa8 = a2[8];
          a0->field_0xb0 = v8;
          a0->field_0xb8 = v10;
          a0->field_0xc0 = v13;
          v8 = a2[0xc];
          v10 = a2[1];
          v13 = a2[2];
          v14 = a2[3];
          a0->field_0x68 = *a2;
          a0->field_0x70 = v10;
          a0->field_0x78 = v13;
          a0->field_0x80 = v14;
          a0->field_0x88 = v11;
          a0->field_0x90 = v12;
          a0->field_0xc8 = v8;
          a0->field_0xd0 = a3;
          a0->field_0x0 = v4;
          a0->field_0x8 = v20;
          a0->field_0x10 = v21;
          a0->field_0x18 = v1;
          a0->field_0x20 = v5;
          a0->field_0x28 = v1;
          a0->field_0xd8 = a4;
          a0->field_0xe0 = v7;
          a0->field_0xe8 = 0;
          a0->field_0xf0 = 0xff;
          return;
        }
      }
      else {
        dat_109519ee0 = v15;
        dat_109519ef0 = v3;
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x68); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  v5 = (void *)0x1;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v6 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8);
  v15 = dat_109519ee0;
  v3 = dat_109519ef0;
  goto label_1005ba834;
}
