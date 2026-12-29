// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <local_turns::SystemPromptPreparation>::resolve
// Address: 0x1015d8a00; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMCsaMBZRxWanwt_11local_turnsNtB2_23SystemPromptPreparation7resolve(struct_89 *a0,struct_88 *a1,int *a2,long a3)
{
  char v1; // tmp
  char v2; // tmp
  char v3; // tmp
  char v4; // tmp
  char v5; // tmp
  char v6; // tmp
  char v7; // tmp
  unsigned long v8; // d0 | stack - 0xc8
  long v9; // tmp_ldxn | x8
  struct_87 *v10; // x0 | x23
  struct_90 *v11; // x0
  unsigned long v12; // d0 | q0 | x27 | x8
  long v13; // x0 | x24
  unsigned long v14; // q1 | x25
  char v15 [16]; // q0
  unsigned long v16; // d0 | d1 | q0 | x26
  unsigned long v17; // d1 | q0 | q1
  unsigned long v18; // q1
  unsigned long v19; // q0 | stack - 0xc0
  unsigned long v20; // d1 | stack - 0xb8
  unsigned long v21; // q1 | stack - 0xb0
  char v22 [16]; // q1 | stack - 0xa8
  char v23 [16]; // q0 | stack - 0x98
  unsigned long v24; // d0 | stack - 0x88
  unsigned long v25; // q0 | stack - 0x80
  unsigned long v26; // d1 | stack - 0x78
  unsigned long v27; // q1 | stack - 0x70
  unsigned long v28; // stack - 0x68 | x9
  
  v13 = a1->field_0xb8;
  if (!v13) {
    v12 = a1->field_0x98;
    v16 = a1->field_0xa0;
    v14 = a1->field_0xa8;
    a0->field_0x80 = a1->field_0x90;
    a0->field_0x88 = v12;
    a0->field_0x90 = v16;
    a0->field_0x98 = v14;
    a0->field_0xa0 = a1->field_0xb0;
    v12 = a1->field_0x58;
    v16 = a1->field_0x60;
    v14 = a1->field_0x68;
    a0->field_0x40 = a1->field_0x50;
    a0->field_0x48 = v12;
    a0->field_0x50 = v16;
    a0->field_0x58 = v14;
    v14 = a1->field_0x78;
    v12 = a1->field_0x80;
    v16 = a1->field_0x88;
    a0->field_0x60 = a1->field_0x70;
    a0->field_0x68 = v14;
    a0->field_0x70 = v12;
    a0->field_0x78 = v16;
    v12 = a1->field_0x18;
    v16 = a1->field_0x20;
    v14 = a1->field_0x28;
    a0->field_0x0 = a1->field_0x10;
    a0->field_0x8 = v12;
    a0->field_0x10 = v16;
    a0->field_0x18 = v14;
    v1 = a1->field_0x30[1];
    v2 = a1->field_0x30[2];
    v3 = a1->field_0x30[3];
    v4 = a1->field_0x30[4];
    v5 = a1->field_0x30[5];
    v6 = a1->field_0x30[6];
    v7 = a1->field_0x30[7];
    v12 = a1->field_0x38;
    v15 = *(char (*)[16])a1->field_0x40;
    a0->field_0x20[0] = a1->field_0x30[0];
    a0->field_0x20[1] = v1;
    a0->field_0x20[2] = v2;
    a0->field_0x20[3] = v3;
    a0->field_0x20[4] = v4;
    a0->field_0x20[5] = v5;
    a0->field_0x20[6] = v6;
    a0->field_0x20[7] = v7;
    *(unsigned long *)&a0->field_0x20[8] = v12;
    *(char (*)[16])&a0->field_0x20[0x10] = v15;
    if ((*a2) && (v13 = *(long *)&a2[2], v13 != -1)) {
      v9 = *(long *)(v13 + 8);
      *(long *)(v13 + 8) = v9 + -1;
      LORelease();
      if (v9 == 1) {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,0x50,8); // tail-call
        return;
      }
    }
    return;
  }
  v14 = a1->field_0xc0;
  v12 = a1->field_0x0;
  v16 = a1->field_0x8;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&v8,a3,0x1095a6ad0);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v10 = (struct_87 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x268,8);
  if (v10) { // branch-flip
    v10->field_0x0 = v12;
    v10->field_0x8 = v16;
    v12 = a1->field_0x98;
    v16 = a1->field_0xa0;
    v17 = a1->field_0xa8;
    v10->field_0x90 = a1->field_0x90;
    v10->field_0x98 = v12;
    v10->field_0xa0 = v16;
    v10->field_0xa8 = v17;
    v12 = a1->field_0xb0;
    v16 = a1->field_0x58;
    v17 = a1->field_0x60;
    v18 = a1->field_0x68;
    v10->field_0x50 = a1->field_0x50;
    v10->field_0x58 = v16;
    v10->field_0x60 = v17;
    v10->field_0x68 = v18;
    v18 = a1->field_0x78;
    v16 = a1->field_0x80;
    v17 = a1->field_0x88;
    v10->field_0x70 = a1->field_0x70;
    v10->field_0x78 = v18;
    v10->field_0x80 = v16;
    v10->field_0x88 = v17;
    v16 = a1->field_0x18;
    v17 = a1->field_0x20;
    v18 = a1->field_0x28;
    v10->field_0x10 = a1->field_0x10;
    v10->field_0x18 = v16;
    v10->field_0x20 = v17;
    v10->field_0x28 = v18;
    v18 = a1->field_0x38;
    v16 = *(unsigned long *)a1->field_0x40;
    v17 = a1->field_0x48;
    v10->field_0x30 = *(unsigned long *)a1->field_0x30;
    v10->field_0x38 = v18;
    v10->field_0x40 = v16;
    v10->field_0x48 = v17;
    v10->field_0xb0 = v12;
    v10->field_0xb8 = v13;
    v10->field_0xc0 = v14;
    v12 = *(unsigned long *)&a2[2];
    v16 = *(unsigned long *)&a2[4];
    v14 = *(unsigned long *)&a2[6];
    v10->field_0xc8 = *(unsigned long *)a2;
    v10->field_0xd0 = v12;
    v10->field_0xd8 = v16;
    v10->field_0xe0 = v14;
    v10->field_0x128 = v24;
    v10->field_0x130 = v25;
    v10->field_0x138 = v26;
    v10->field_0x140 = v27;
    v10->field_0x148 = v28;
    v10->field_0xe8 = v8;
    v10->field_0xf0 = v19;
    v10->field_0xf8 = v20;
    v10->field_0x100 = v21;
    *(char (*)[16])v10->field_0x108 = *(unsigned __int128 *)v22;
    *(char (*)[16])&v10->field_0x108[0x10] = *(unsigned __int128 *)v23;
    v10->field_0x260 = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v11 = (struct_90 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
    if (v11) {
      v11->field_0x0 = (unsigned long *)v10;
      v11->field_0x8 = 0x1095a4ab8;
      __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputNtNtCs9gzNNEMJy83_12delta_runner16turn_environment18SystemPromptInputsEL_EEECsaMBZRxWanwt_11local_turns(a0,a3 + 0x298,v11,0x1095a4ad8,0x1095a6ad0);
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x268);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
