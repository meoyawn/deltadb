// Generated c pseudocode; not original source.
// Address: 0x10610f4b4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client27insert_history_deltas_batch(unsigned long *a0,unsigned long a1,unsigned long *a2,unsigned long a3,unsigned long a4)
{
  bool v1; // tmp
  long v2; // tmp
  unsigned long v3; // stack - 0xc0 | x22 | x8 | x9
  char v4 [304]; // stack - 0x1f8
  unsigned long v5; // stack - 0x298 | x2
  unsigned long v6; // stack - 0x288 | x8
  unsigned long v7; // d0 | stack - 0x280 | stack - 0xb0
  unsigned long v8; // stack - 0x208 | x0 | x20
  unsigned long v9; // d0 | stack - 0x280 | stack - 0xb0
  unsigned long v10; // stack - 0x290 | x3
  unsigned long v11; // q0 | stack - 0x278 | stack - 0xa8
  unsigned long v12; // d1 | d2 | stack - 0x270 | stack - 0xa0
  unsigned long v13; // q1 | q2 | stack - 0x268 | stack - 0x98
  char v14 [16]; // d1 | q1 | stack - 0x260 | stack - 0x90
  char v15 [16]; // d0 | q0 | stack - 0x250 | stack - 0x80
  unsigned long v16; // d0 | stack - 0x240 | stack - 0x70
  unsigned long v17; // q0 | stack - 0x238 | stack - 0x68
  unsigned long v18; // d1 | d2 | stack - 0x230 | stack - 0x60
  unsigned long v19; // q1 | q2 | stack - 0x228 | stack - 0x58
  unsigned long v20; // d0 | stack - 0x220 | stack - 0x50
  unsigned long v21; // q0 | stack - 0x218 | stack - 0x48
  unsigned long *v22; // stack - 0x200 | x8
  unsigned long v23; // stack - 0xc8
  unsigned long v24; // stack - 0xc0 | x22 | x8 | x9
  unsigned long *v25; // stack - 0xb8 | x8
  unsigned long v26; // q0 | stack - 0x278 | stack - 0xa8
  unsigned long v27; // d1 | d2 | stack - 0x270 | stack - 0xa0
  unsigned long v28; // q1 | q2 | stack - 0x268 | stack - 0x98
  char v29 [16]; // q1 | stack - 0x260 | stack - 0x90
  char v30 [16]; // q0 | stack - 0x250 | stack - 0x80
  unsigned long v31; // d0 | stack - 0x240 | stack - 0x70
  unsigned long v32; // q0 | stack - 0x238 | stack - 0x68
  unsigned long v33; // d1 | d2 | stack - 0x230 | stack - 0x60
  unsigned long v34; // q1 | q2 | stack - 0x228 | stack - 0x58
  unsigned long v35; // d0 | stack - 0x220 | stack - 0x50
  unsigned long v36; // q0 | stack - 0x218 | stack - 0x48
  
  v2 = 0x10;
  v3 = a2[2];
  if (*a2 <= 1) {
    v2 = 0;
    v3 = *a2;
  }
  *(unsigned long *)((long)a2 + v2) = 0;
  v5 = a3;
  v10 = a4;
  memcpy(v4,a2,0x130);
  v6 = 0;
  v22 = &v5;
  v23 = 0;
  v25 = &v6;
  v7 = 0;
  v8 = a1;
  v24 = v3;
  __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb6client21InsertedHistoryDeltasj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtB1O_8adapters12GenericShuntINtNtB2O_3map3MapINtB6_8IntoIterATNtNtBN_7history9HistoryIdNtNtBN_5delta10TimelineIdINtNtCshxvaOLs88l5_5alloc3vec3VecNtB3R_17HistoryDeltaBatchEINtNtB1Q_6option6OptionNtBL_23PendingTimelineCreationEEB1D_ENCNvMsY_BL_NtBL_6Client27insert_history_deltas_batch0EINtNtB1Q_6result6ResultNtNtB1Q_7convert10InfallibleNtCs6SvTSpOxgPN_6anyhow5ErrorEEEBN_(&v7,&v8);
  v16 = v31;
  v17 = v32;
  v18 = v33;
  v19 = v34;
  v20 = v35;
  v21 = v36;
  v9 = v7;
  v11 = v26;
  v12 = v27;
  v13 = v28;
  memcpy(&v14,&v29,0x10);
  memcpy(&v15,&v30,0x10);
  v1 = v6 == 0;
  if (v1) {
    *(unsigned long *)v14 = SUB168(*(unsigned __int128 *)v29,0);
    *(unsigned long *)&v14[8] = SUB168(*(unsigned __int128 *)v29,8);
    *(unsigned long *)v15 = SUB168(*(unsigned __int128 *)v30,0);
    *(unsigned long *)&v15[8] = SUB168(*(unsigned __int128 *)v30,8);
    a0[7] = *(unsigned long *)v15;
    a0[8] = *(unsigned long *)&v15[8];
    a0[9] = v31;
    a0[10] = v32;
    a0[0xb] = v33;
    a0[0xc] = v34;
    a0[0xd] = v35;
    a0[0xe] = v36;
    a0[1] = v7;
    a0[2] = v26;
    a0[3] = v27;
    a0[4] = v28;
    a0[5] = *(unsigned long *)v14;
    a0[6] = *(unsigned long *)&v14[8];
  }
  else {
    a0[1] = v6;
    __RNvXsz_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecANtNtCs3D23YHuNlAj_7deltadb6client21InsertedHistoryDeltasj1_ENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBM_(&v9);
  }
  *a0 = (unsigned long)!v1;
  return;
}
