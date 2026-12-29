// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::directory_name_for::<&thread::ThreadId>
// Address: 0x101134468; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RINvCs22YO9kUvf1T_14worktree_mount18directory_name_forRNtCsd3o7nXBhynO_6thread8ThreadIdECs8hsSsqM5tuH_9delta_app(unsigned long *a0,struct_134 *a1)
{
  unsigned char v1; // w23
  char v2; // w10 | w11 | w16
  unsigned int v3; // stack - 0xf0 | w22
  unsigned int v4; // stack - 0xec | w21
  unsigned int v5; // w11
  unsigned int v6; // tmp
  char v7 [16]; // d0 | q0 | ram 0x107bc2470 | stack - 0x160
  unsigned long v8; // d0 | stack - 0x160 | stack - 0xf0 | w21 | w22 | x23 | x8
  unsigned long v9; // q0 | stack - 0x138 | stack - 0xc8
  char v10 [16]; // q0 | stack - 0x60 | stack - 0x70 | stack - 0x80
  char *v11; // x0 | x1 | x20
  unsigned long v12; // stack - 0x48 | stack - 0x90 | x2 | x21 | x8
  unsigned long v13; // x22 | x8
  unsigned long v14; // x14
  unsigned long v15; // x16
  char *v16; // stack - 0xe8 | x0 | x1 | x20
  unsigned long v17; // x21
  char v18 [16]; // d1 | q1 | ram 0x107bc2480 | stack - 0x150
  long v19; // d0 | stack - 0x140 | stack - 0xd0 | x8
  unsigned long v20; // q0 | stack - 0x138
  unsigned long v21; // d1 | stack - 0x130
  unsigned long v22; // q1 | stack - 0x128
  unsigned long v23; // d0 | stack - 0x120
  unsigned long v24; // q0 | stack - 0x118
  unsigned long v25; // d1 | stack - 0x110
  unsigned long v26; // q1 | stack - 0x108
  unsigned long v27; // d2 | stack - 0x100
  unsigned char v28; // stack - 0x88 | stack - 0xf8 | w22
  undefined7 v29; // stack - 0xf7
  char *v30; // stack - 0xe8 | x0 | x1 | x20 | x8
  unsigned long v31; // d1 | stack - 0x150 | stack - 0xe0 | x9
  unsigned long v32; // q1 | stack - 0x148 | stack - 0xd8
  long v33; // d0 | stack - 0x140 | stack - 0xd0 | stack - 0xe0 | x8 | x9
  unsigned long v34; // d1 | stack - 0x130 | stack - 0xc0
  unsigned long v35; // q1 | stack - 0x128 | stack - 0xb8
  unsigned long v36; // d0 | stack - 0x120 | stack - 0xb0
  unsigned long v37; // q0 | stack - 0x118 | stack - 0xa8
  unsigned long v38; // d1 | stack - 0x110 | stack - 0xa0
  unsigned long v39; // q1 | stack - 0x108 | stack - 0x98
  unsigned long v40; // d2 | stack - 0x100 | stack - 0x48 | stack - 0x90 | x21
  unsigned long v41; // q2 | stack - 0x88
  char v42 [16]; // q0 | stack - 0x60 | stack - 0x70 | stack - 0x80
  char v43 [16]; // q0 | stack - 0x60 | stack - 0x70 | stack - 0x80
  unsigned long v44; // stack - 0x50
  unsigned long v45; // stack - 0x48 | stack - 0x90 | x21
  
  v28 = 0;
  v26 = 0;
  v27 = 0;
  v24 = 0;
  v25 = 0;
  v22 = 0;
  v23 = 0;
  v20 = 0;
  v21 = 0;
  memcpy(&v7,&dat_107bc2470,0x10);
  memcpy(&v18,&dat_107bc2480,0x10);
  v19 = 0;
  v17 = 0x10;
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,&a1[2],0x10);
  v8 = a1->field_0x0;
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,&v8,8);
  v1 = a1->field_0x8;
  v8 = v1;
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,&v8,8);
  if (!(v1 & 1)) {
    v17 = 0x14;
    v8 = 0x14;
    __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,&v8,8);
  }
  __RNvXs1_Cs22YO9kUvf1T_14worktree_mountNtB5_12Sha256HasherNtNtCs8Mbv00yxnRz_4core4hash6Hasher5write(v7,a1->field_0x9,v17);
  v33 = v19;
  v9 = v20;
  v34 = v21;
  v35 = v22;
  v36 = v23;
  v37 = v24;
  v38 = v25;
  v39 = v26;
  v40 = v27;
  v8 = *(unsigned long *)v7;
  v30 = (char *)*(unsigned long *)&v7[8];
  v31 = *(unsigned long *)v18;
  v32 = *(unsigned long *)&v18[8];
  v16 = (char *)&v9;
  v13 = v28;
  v12 = v19 << 9 | v13 << 3;
  v12 = (v12 & 0xff00ff00ff00ff00) >> 8 | (v12 & 0xff00ff00ff00ff) << 8;
  v12 = (v12 & 0xffff0000ffff0000) >> 0x10 | (v12 & 0xffff0000ffff) << 0x10;
  v12 = v12 >> 0x20 | v12 << 0x20;
  v16[v13] = '\x80';
  v41 = CONCAT71(v29,v28);
  if (v28 != 0x3f) {
    bzero((void *)((long)&v9 + v13 + 1),v13 ^ 0x3f);
    if (7 < (v13 ^ 0x38)) {
      v11 = v16;
      v40 = v12;
      goto label_1011345c4;
    }
  }
  __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(&v8,v16,1);
  *(unsigned __int128 *)v10 = ZEXT816(0);
  v44 = 0;
  v11 = v10;
  memcpy(&v42,&v10,0x10);
  memcpy(&v43,&v10,0x10);
  v45 = v12;
label_1011345c4:
  __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(&v8,v11,1);
  v3 = v8;
  v4 = ((unsigned int *)&v8)[1];
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v11 = (char *)__RNvCs1njKG4L9aB3_7___rustc19___rust_alloc_zeroed(0xc,1);
  if (v11) { // branch-flip
    v6 = v3 & 0xff00ff;
    v3 = (v3 & 0xff00ff00) >> 8 | v6 << 8;
    v4 = (v4 & 0xff00ff00) >> 8 | (v4 & 0xff00ff) << 8;
    v5 = v4 >> 0x10 | v4 << 0x10;
    v13 = (unsigned long)(v3 & 0xff0000) | (unsigned long)(v6 >> 0x10) << 8;
    v14 = (unsigned long)((v3 & 0xffff) >> 8) << 8 | (unsigned long)(v5 & 0xff);
    v15 = (unsigned long)(v5 & 0xff00) | v14 << 0x10;
    v12 = v15 | v4 & 0xff;
    v2 = "0123456789abcdefghjkmnpqrstvwxyzalphabet is ASCII"[((v12 << 0x20 | (unsigned long)v5) >> 0x18 & 0xffffffff) >> 5 & 0x1f];
    v11[0xb] = "0123456789abcdefghjkmnpqrstvwxyzalphabet is ASCII"[(unsigned long)((v4 & 0xffff) >> 8) & 0x1f];
    v11[10] = v2;
    v11[9] = "0123456789abcdefghjkmnpqrstvwxyzalphabet is ASCII"[(unsigned long)((v4 & 0xff) >> 2) & 0x1f];
    v2 = "0123456789abcdefghjkmnpqrstvwxyzalphabet is ASCII"[v15 >> 0xc & 0x1f];
    v11[8] = "0123456789abcdefghjkmnpqrstvwxyzalphabet is ASCII"[v12 >> 7 & 0x1f];
    v11[7] = v2;
    v11[6] = "0123456789abcdefghjkmnpqrstvwxyzalphabet is ASCII"[(unsigned long)((v5 & 0xff) >> 1) & 0x1f];
    v2 = "0123456789abcdefghjkmnpqrstvwxyzalphabet is ASCII"[(v3 & 0xffff) >> 0xb];
    v11[5] = "0123456789abcdefghjkmnpqrstvwxyzalphabet is ASCII"[v14 >> 6 & 0x1f];
    v11[4] = v2;
    v11[3] = "0123456789abcdefghjkmnpqrstvwxyzalphabet is ASCII"[(v3 & 0xff) & 0x1fUL];
    v2 = "0123456789abcdefghjkmnpqrstvwxyzalphabet is ASCII"[(unsigned long)(v6 >> 0x12) & 0x1f];
    v11[2] = "0123456789abcdefghjkmnpqrstvwxyzalphabet is ASCII"[(v13 | v3 & 0xff) >> 5 & 0x1f];
    v11[1] = v2;
    *v11 = "0123456789abcdefghjkmnpqrstvwxyzalphabet is ASCII"[v13 >> 0xf & 0x1f];
    __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&v8,v11,0xc);
    v16 = v11;
    if (v8 != 1) {
      *a0 = 0xc;
      a0[1] = (unsigned long)v11;
      a0[2] = 0xc;
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xc);
  }
  v33 = v31;
  v8 = 0xc;
  v31 = 0xc;
  v32 = (unsigned long)v30;
  v30 = v16;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("alphabet is ASCII",0x11,&v8,0x109584ec8,0x10957fd10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
