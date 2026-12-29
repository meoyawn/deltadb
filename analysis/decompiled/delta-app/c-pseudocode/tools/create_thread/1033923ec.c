// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <tools::create_thread::CreateThreadRequest>::from_input
// Address: 0x1033923ec; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCsjRfj4QlNGuc_5tools13create_threadNtB2_19CreateThreadRequest10from_input(struct_125 *a0,undefined16 a1,undefined16 a2,char a3[16],char (*a4)[16],char (*a5)[16],struct_126 *a6)
{
  char v1 [16]; // d1 | q0 | q1 | stack - 0x148 | stack - 0x150 | stack - 0x198 | stack - 0x1a0 | stack - 0xb8 | stack - 0xc0
  char v2 [16]; // d2 | q2 | stack - 0x100 | stack - 0x108 | stack - 0x1c0
  long v3; // stack - 0x110 | x26
  char v4; // tmp
  char v5; // tmp
  char v6; // tmp
  char v7; // tmp
  char v8; // tmp
  char v9; // tmp
  char v10; // tmp
  char v11; // tmp
  long v12; // tmp
  long v13; // d0 | stack - 0x110 | x26
  unsigned long v14; // x0 | x25
  unsigned long v15; // x1
  long v16; // x1 | x21
  long v17; // x24
  char v18 [16]; // d0 | q0 | stack - 0x160 | stack - 0x1b0 | stack - 0xc8 | stack - 0xd0
  unsigned long v19; // d1 | stack - 0x150 | stack - 0x1a0 | stack - 0xc0
  unsigned long v20; // q1 | stack - 0x148 | stack - 0x198 | stack - 0xb8
  long v21; // d0 | stack - 0x140 | stack - 0x190 | stack - 0xf8
  long v22; // q0 | stack - 0x138 | stack - 0x188 | stack - 0xf0
  long v23; // d1 | stack - 0x130 | stack - 0x180 | stack - 0xe8
  long v24; // q1 | stack - 0x128 | stack - 0x178 | stack - 0xe0
  long v25; // stack - 0x120 | stack - 0x170 | stack - 0xd8 | x8
  long v26; // d2 | q0 | stack - 0x108
  long v27; // d1 | stack - 0x100
  long v28; // d0 | q1 | stack - 0x140 | stack - 0x190 | stack - 0xf8
  long v29; // d0 | q0 | stack - 0x138 | stack - 0x188 | stack - 0xf0
  long v30; // d1 | q0 | stack - 0x130 | stack - 0x180 | stack - 0xe8
  long v31; // d1 | q1 | stack - 0x128 | stack - 0x178 | stack - 0xe0
  long v32; // q1 | stack - 0x120 | stack - 0x170 | stack - 0xd8 | x8
  long v33; // d0 | stack - 0xd0
  long v34; // q0 | stack - 0xc8
  long v35; // d1 | stack - 0x150 | stack - 0x1a0 | stack - 0xc0
  long v36; // q1 | stack - 0x148 | stack - 0x198 | stack - 0xb8
  unsigned long v37; // d0 | stack - 0xb0
  long v38; // q0 | stack - 0xa8
  long v39; // d1 | stack - 0xa0
  long v40; // q1 | stack - 0x98
  char v41 [16]; // q3 | stack - 0x90
  long v42; // stack - 0x80 | x8
  long v43; // d0 | stack - 0x70
  long v44; // q0 | stack - 0x68
  
  v14 = ((unsigned long *)*a4)[1];
  v15 = *(unsigned long *)a4[1];
  if (!SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsjRfj4QlNGuc_5tools(v14,v15),8)) {
    a0->field_0x8 = -0x8000000000000000;
label_10339248c:
    a0->field_0x0 = -2;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread15message_segment18AgentActorMetadataECsjRfj4QlNGuc_5tools(a6);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsjRfj4QlNGuc_5tools13create_thread17CreateThreadInputEBF_(a4); // tail-call
    return;
  }
  v16 = *(long *)a4[3];
  if (v16 != -1) { // branch-flip
    __RNvNtCsjRfj4QlNGuc_5tools9subagents29parse_subagent_model_selector(&v13,*(unsigned long *)&a4[3][8],*(unsigned long *)a4[4]);
    *(unsigned long *)&v2[8] = v27;
    *(unsigned long *)v2 = v26;
    *(unsigned long *)&v18[8] = v34;
    *(unsigned long *)v18 = v33;
    if (v13 == -3) {
      a0->field_0x8 = -0x7fffffffffffffff;
      a0->field_0x10 = v26;
      goto label_10339248c;
    }
    v17 = *(long *)&a4[1][8];
    v3 = v13;
    v19 = v35;
    v20 = v36;
    v21 = v28;
    v22 = v29;
    v23 = v30;
    v24 = v31;
    v25 = v32;
  }
  else {
    v17 = *(long *)&a4[1][8];
    v3 = -2;
  }
  if (v17 != -1) {
    v14 = *(unsigned long *)a4[2];
    v15 = *(unsigned long *)&a4[2][8];
    if (SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsjRfj4QlNGuc_5tools(v14,v15),8)) { // branch-flip
      v43 = *(long *)a4[2];
      v44 = *(long *)&a4[2][8];
    }
    else {
      if (v17)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,v17,1);
      v17 = -1;
    }
  }
  v33 = a6->field_0x40;
  v34 = a6->field_0x48;
  v35 = a6->field_0x50;
  v36 = a6->field_0x58;
  v37 = *(unsigned long *)a6->field_0x60;
  v38 = a6->field_0x68;
  v4 = a6->field_0x60[0];
  v5 = a6->field_0x60[1];
  v6 = a6->field_0x60[2];
  v7 = a6->field_0x60[3];
  v8 = a6->field_0x60[4];
  v9 = a6->field_0x60[5];
  v10 = a6->field_0x60[6];
  v11 = a6->field_0x60[7];
  v12 = a6->field_0x68;
  v39 = a6->field_0x70;
  v40 = a6->field_0x78;
  v13 = a6->field_0x0;
  v26 = a6->field_0x8;
  v27 = a6->field_0x10;
  v28 = a6->field_0x18;
  v29 = a6->field_0x20;
  v30 = a6->field_0x28;
  v31 = a6->field_0x30;
  v32 = a6->field_0x38;
  *(unsigned __int128 *)v41 = *a4;
  v42 = *(long *)a4[1];
  a0->field_0x70 = v39;
  a0->field_0x78 = v40;
  *&a0->field_0x80 = *(unsigned __int128 *)v41;
  a0->field_0x20 = v29;
  a0->field_0x28 = v30;
  a0->field_0x30 = v31;
  a0->field_0x38 = v32;
  a0->field_0x40 = v33;
  a0->field_0x48 = v34;
  a0->field_0x50 = v35;
  a0->field_0x58 = v36;
  a0->field_0x60[0] = v4;
  a0->field_0x60[1] = v5;
  a0->field_0x60[2] = v6;
  a0->field_0x60[3] = v7;
  a0->field_0x60[4] = v8;
  a0->field_0x60[5] = v9;
  a0->field_0x60[6] = v10;
  a0->field_0x60[7] = v11;
  *(long *)&a0->field_0x60[8] = v12;
  a0->field_0x0 = v13;
  a0->field_0x8 = v26;
  a0->field_0x10 = v27;
  a0->field_0x18 = v28;
  a0->field_0x90 = v42;
  a0->field_0x98 = v17;
  a0->field_0xa0 = v43;
  a0->field_0xa8 = v44;
  a0->field_0xb0 = v3;
  *&a0->field_0xb8 = *(unsigned __int128 *)v2;
  a0->field_0xc8 = v21;
  a0->field_0xd0 = v22;
  a0->field_0xd8 = v23;
  a0->field_0xe0 = v24;
  a0->field_0xe8 = v25;
  *(unsigned long *)&v1[8] = v20;
  *(unsigned long *)v1 = v19;
  a0->field_0xf0 = *(unsigned long *)v18;
  a0->field_0xf8 = *(unsigned long *)&v18[8];
  *&a0->field_0x100 = *(unsigned __int128 *)v1;
  a0->field_0x110 = 0;
  a0->field_0x120 = 0;
  *(unsigned __int128 *)v1 = *a5;
  *(unsigned long *)((long)&a0[1].field_0x0 + 6) = *(unsigned long *)((long)*a5 + 0xd);
  *(char (*)[16])a0->field_0x121 = *(unsigned __int128 *)v1;
  if ((v16 != -1) && (v16))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&a4[3][8],v16,1);
  v16 = *(long *)&a4[4][8];
  if ((v16 != -1) && (v16)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)a4[5],v16,1); // tail-call
    return;
  }
  return;
}
