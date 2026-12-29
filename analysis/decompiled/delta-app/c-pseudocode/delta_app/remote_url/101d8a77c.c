// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::remote_url::remote_url
// Address: 0x101d8a77c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCsf6Ugp14WWaS_9delta_app10remote_url10remote_url(char (*a0)[16])
{
  char v1 [16]; // q0 | ram 0x107dda2ba | ram 0x107dda2bb | ram 0x107dda2bc | ram 0x107dda2bd | ram 0x107dda2be | ram 0x107dda2bf | ram 0x107dda2c0 | ram 0x107dda2c1 | ram 0x107dda2c2 | ram 0x107dda2c3 | ram 0x107dda2c4 | ram 0x107dda2c5 | ram 0x107dda2c6 | ram 0x107dda2c7 | ram 0x107dda2c8 | ram 0x107dda2c9
  char v2 [16]; // q0 | stack - 0x98 | stack - 0xa0 | x8
  unsigned long v3; // q1
  unsigned int v4; // ram 0x1099eb420 | stack - 0x80 | w13
  unsigned int v5; // ram 0x1099eb424 | stack - 0x7c | w14
  unsigned short v6; // ram 0x1099eb428 | stack - 0x78 | w8
  unsigned short v7; // ram 0x1099eb42a | stack - 0x76 | w9
  unsigned int v8; // ram 0x1099eb43c | stack - 0x64 | w10
  unsigned long v9; // d0 | d2 | ram 0x1099eb440 | stack - 0x60
  unsigned long v10; // q0 | q2 | ram 0x1099eb448 | stack - 0x58
  char v11; // ram 0x1099eb450 | stack - 0x50 | w8
  long v12; // d0 | stack - 0xa0 | x8
  unsigned long v13 [2]; // stack - 0x48
  char (*v14)[16]; // x0 | x20
  long v15; // q0 | stack - 0x98 | x1
  unsigned long v16; // d1 | stack - 0x90
  unsigned int v17; // stack - 0x88
  unsigned int v18; // stack - 0x84
  unsigned int v19; // stack - 0x80
  unsigned int v20; // stack - 0x7c
  unsigned short v21; // stack - 0x78
  unsigned short v22; // stack - 0x76
  unsigned int v23; // stack - 0x74
  unsigned int v24; // stack - 0x70
  unsigned int v25; // stack - 0x6c
  unsigned int v26; // stack - 0x68
  unsigned int v27; // stack - 0x64
  unsigned long v28; // d0 | stack - 0x60
  unsigned long v29; // q0 | stack - 0x58
  char v30; // stack - 0x50
  undefined7 v31; // stack - 0x4f
  unsigned long v32; // stack - 0x38
  unsigned long v33; // stack - 0x28
  
  if (!dat_1099eb3a0 && dat_1099eb3a8 != -1) {
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v12,0x1099eb400);
    v11 = dat_1099eb450;
    v10 = dat_1099eb448;
    v9 = dat_1099eb440;
    v8 = dat_1099eb43c;
    v7 = dat_1099eb42a;
    v6 = dat_1099eb428;
    v5 = dat_1099eb424;
    v4 = dat_1099eb420;
    v24 = (unsigned int)((unsigned long)dat_1099eb42c >> 0x20);
    v23 = (unsigned int)dat_1099eb42c;
    v26 = (unsigned int)((unsigned long)dat_1099eb434 >> 0x20);
    v25 = (unsigned int)dat_1099eb434;
    v3 = CONCAT44(dat_1099eb41c,dat_1099eb418);
    *(long *)*a0 = v12;
    *(long *)&(*a0)[8] = v15;
    *(unsigned long *)a0[1] = v16;
    *(unsigned long *)&a0[1][8] = v3;
    *(unsigned long *)a0[5] = CONCAT71(v31,v11);
    *(unsigned long *)a0[3] = CONCAT44(v25,v24);
    *(unsigned long *)&a0[3][8] = CONCAT44(v8,v26);
    *(unsigned long *)a0[4] = v9;
    *(unsigned long *)&a0[4][8] = v10;
    *(unsigned long *)a0[2] = CONCAT44(v5,v4);
    *(unsigned long *)&a0[2][8] = CONCAT44(v23,CONCAT22(v7,v6));
    return;
  }
  __RNvNvNtCs82bWklYMk3w_3std3env3var5inner(&v12,0x1078019f0,0x10);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v14 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x15,1);
  if (v14) {
    v1[0xd] = s_107dda2b1[0x16];
    v1[0xe] = s_107dda2b1[0x17];
    v1[0xf] = s_107dda2b1[0x18];
    v1[0] = s_107dda2b1[9];
    v1[1] = s_107dda2b1[10];
    v1[2] = s_107dda2b1[0xb];
    v1[3] = s_107dda2b1[0xc];
    v1[4] = s_107dda2b1[0xd];
    v1[5] = s_107dda2b1[0xe];
    v1[6] = s_107dda2b1[0xf];
    v1[7] = s_107dda2b1[0x10];
    v1[8] = s_107dda2b1[0x11];
    v1[9] = s_107dda2b1[0x12];
    v1[10] = s_107dda2b1[0x13];
    v1[0xb] = s_107dda2b1[0x14];
    v1[0xc] = s_107dda2b1[0x15];
    *v14 = *(unsigned __int128 *)v1;
    *(unsigned long *)&(*v14)[0xd] = CONCAT53(s_107dda2b1._25_5_,s_107dda2b1._22_3_);
    if (((v12 != 1) || (v15 != -1)) && (v15))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,v15,1);
    v33 = 0;
    v13[0] = 0;
    v32 = 0;
    __RNvMCs3N5aYKVk5GD_3urlNtB2_12ParseOptions5parse(&v12,v13,v14,0x15);
    if (v12 != -1) { // branch-flip
      *(unsigned long *)a0[2] = CONCAT44(v20,v19);
      *(unsigned long *)&a0[2][8] = CONCAT44(v23,CONCAT22(v22,v21));
      *(unsigned long *)a0[3] = CONCAT44(v25,v24);
      *(unsigned long *)&a0[3][8] = CONCAT44(v27,v26);
      *(unsigned long *)a0[4] = v28;
      *(unsigned long *)&a0[4][8] = v29;
      *(unsigned long *)a0[5] = CONCAT71(v31,v30);
      *(unsigned long *)&v2[8] = v15;
      *(unsigned long *)v2 = v12;
      *a0 = *(unsigned __int128 *)v2;
      *(unsigned long *)a0[1] = v16;
      *(unsigned long *)&a0[1][8] = CONCAT44(v18,v17);
    }
    else {
      *(unsigned long *)*a0 = 0xffffffffffffffff;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,0x15,1);
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x15); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
