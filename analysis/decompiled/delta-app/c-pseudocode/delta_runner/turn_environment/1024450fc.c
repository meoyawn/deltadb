// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_runner::turn_environment::prepare_turn
// Address: 0x1024450fc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs9gzNNEMJy83_12delta_runner16turn_environment12prepare_turn(void *a0,unsigned long a1,void *a2,void *a3,unsigned long a4) // return-dupe x2
{
  unsigned int v1; // w24 | w9
  char v2; // w8 | w9
  unsigned char v3; // w22
  undefined5 v4; // tmp
  char v5; // stack - 0x2938 | stack - 0x401c | w8
  char v6 [3912]; // stack - 0x3fa8
  char v7 [312]; // stack - 0x2b88
  unsigned long v8; // d0 | stack - 0x297d
  long *v9; // stack - 0x2938 | stack - 0x2a30 | stack - 0x401c | w8 | x10
  unsigned long v10; // d0 | stack - 0x2a10
  unsigned long v11; // d0 | stack - 0x2968
  long *v12 [2]; // stack - 0x2a50 | x8
  char v13 [1072]; // stack - 0x1490
  long *v14; // stack - 0x2a20 | x12 | x8
  long *v15 [2]; // stack - 0x2a40 | x8
  long *v16; // stack - 0x2a30 | x10 | x8
  long v17; // tmp_ldxn | x11 | x13 | x8
  char v18; // w0
  unsigned long v19; // stack - 0x1510 | stack - 0x3fe8 | x14 | x20
  unsigned long v20; // d0 | q0 | stack - 0x3ff8 | x10 | x15
  unsigned long v21; // d1 | q0 | stack - 0x4000 | x16 | x8
  long v22; // stack - 0x4018 | x20 | x8
  long *v23; // stack - 0x1518 | x26
  char v24 [16]; // q0 | stack - 0x3fd0
  unsigned long v25; // q1
  char v26 [16]; // q3
  char v27 [16]; // q1 | q4 | stack - 0x3fc0
  char v28 [16]; // q2 | q5 | stack - 0x3fe0
  unsigned long v29; // d0 | stack - 0x3fe0
  unsigned long v30; // q0 | stack - 0x3fd8
  unsigned long v31; // d0 | stack - 0x3fd0
  unsigned long v32; // q0 | stack - 0x3fc8
  unsigned long v33; // d0 | stack - 0x3fc0
  unsigned long v34; // q0 | stack - 0x3fb8
  unsigned long v35; // stack - 0x3060
  unsigned long v36; // stack - 0x2a28 | x11
  unsigned long v37; // stack - 0x2a18 | x13
  unsigned long v38; // q0 | stack - 0x2a08
  char v39 [16]; // q1 | stack - 0x2a00
  unsigned long v40; // d2 | stack - 0x29f0
  unsigned long v41; // q2 | stack - 0x29e8
  char v42 [16]; // q3 | stack - 0x29e0
  char v43 [16]; // q2 | stack - 0x29d0
  unsigned long v44; // d0 | stack - 0x29c0
  unsigned long v45; // q0 | stack - 0x29b8
  unsigned long v46; // d1 | stack - 0x29b0
  unsigned long v47; // q1 | stack - 0x29a8
  unsigned long v48; // d2 | stack - 0x29a0
  unsigned long v49; // q2 | stack - 0x2998
  unsigned long v50; // stack - 0x2990 | x10
  undefined5 v51; // stack - 0x2975
  undefined3 v52; // stack - 0x2970
  undefined5 v53; // stack - 0x296d
  unsigned long v54; // q0 | stack - 0x2960
  unsigned long v55; // stack - 0x2958 | x8
  char v56 [16]; // d0 | q0 | stack - 0x2930 | stack - 0x2950
  unsigned long v57; // stack - 0x2920 | stack - 0x2940 | x8
  unsigned long v58; // stack - 0x2930 | stack - 0x2a28 | x11
  long *v59; // stack - 0x2928 | stack - 0x2a20 | x12
  unsigned long v60; // stack - 0x2920 | stack - 0x2a18 | x13 | x8
  unsigned long v61; // stack - 0x2060
  long *v62; // stack - 0x1518 | x26
  unsigned long v63; // stack - 0x1510 | stack - 0x3fe8 | x14 | x20
  unsigned char v64; // stack - 0x1508 | w9
  unsigned long v65; // d0 | stack - 0x1500
  unsigned long v66; // q0 | stack - 0x14f8
  unsigned long v67; // stack - 0x14f0 | x8
  unsigned long v68; // d0 | stack - 0x14e8 | stack - 0x3fe0
  unsigned long v69; // q0 | stack - 0x14e0 | stack - 0x3fd8
  unsigned long v70; // d0 | stack - 0x14d8
  unsigned long v71; // q0 | stack - 0x14d0
  char v72 [16]; // q1 | stack - 0x14c8
  char v73 [16]; // q0 | stack - 0x14b8
  unsigned long v74; // d0 | stack - 0x14a8 | stack - 0x297d
  undefined5 v75; // stack - 0x14a0 | stack - 0x2975
  undefined3 v76; // stack - 0x149b | stack - 0x2970
  undefined5 v77; // stack - 0x1498 | stack - 0x296d
  unsigned long v78; // stack - 0x1060
  
  v78 = 0;
  v61 = 0;
  v35 = 0;
  memcpy(v6,a3,0x1420);
  memcpy(v7,(void *)((long)a3 + 0x1420),0x178);
  v27 = *(char (*)[16])((long)a3 + 0x1648);
  v22 = ((long *)a3)[0x2cb];
  v2 = ((char *)a3)[0x16cc];
  v1 = *(unsigned int *)(undefined5 *)((long)a3 + 0x16c8);
  v4 = *(undefined5 *)((long)a3 + 0x16c8);
  v28 = *(char (*)[16])((long)a3 + 0x1678);
  v20 = ((unsigned long *)a3)[0x2b3];
  v21 = ((unsigned long *)a3)[0x2b4];
  v44 = ((unsigned long *)a3)[0x2c2];
  v45 = ((unsigned long *)a3)[0x2c3];
  v46 = ((unsigned long *)a3)[0x2c4];
  v47 = ((unsigned long *)a3)[0x2c5];
  v48 = ((unsigned long *)a3)[0x2c6];
  v49 = ((unsigned long *)a3)[0x2c7];
  v50 = ((unsigned long *)a3)[0x2c8];
  *(unsigned __int128 *)v39 = *(char (*)[16])((long)a3 + 0x15d0);
  v40 = ((unsigned long *)a3)[700];
  v41 = ((unsigned long *)a3)[0x2bd];
  *(unsigned __int128 *)v42 = *(char (*)[16])((long)a3 + 0x15f0);
  *(unsigned __int128 *)v43 = *(char (*)[16])((long)a3 + 0x1600);
  v10 = ((unsigned long *)a3)[0x2b8];
  v38 = ((unsigned long *)a3)[0x2b9];
  v23 = ((long **)a3)[0x2b5];
  v19 = ((unsigned long *)a3)[0x2b6];
  v3 = ((unsigned char *)a3)[0x15b8];
  v24 = *(char (*)[16])((long)a3 + 0x1688);
  v17 = *v16;
  *v16 = v17 + 1;
  if ((0 <= v17) && (v17 = *v14, *v14 = v17 + 1, 0 <= v17)) {
    v9 = v16;
    v58 = v36;
    v59 = v14;
    v60 = v37;
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread28ensure_agent_actor_for_model(&v8,v6,&v9);
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread30set_assistant_turn_agent_actor(v6,&v10,&v8);
    __RNvNtCs9gzNNEMJy83_12delta_runner10turn_tools21turn_tool_definitions(&v11,v22 + 0x10,v7,v6,(unsigned long)v4);
    v18 = __RNvMNtCsjRfj4QlNGuc_5tools11apply_patchNtB2_14ApplyPatchTool10is_offered(v54,v55);
    __RNvNtNtCs5yj3heXl1W2_12delta_common11thread_view17thinking_selector35thinking_request_settings_for_model(&v9,v6,v12,v7);
    v5 = *(char *)&v9;
    *(unsigned long *)&v56[8] = (unsigned long)v59;
    *(unsigned long *)v56 = v58;
    v57 = v60;
    __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v13,v6);
    v17 = *v23;
    *v23 = v17 + 1;
    if (0 <= v17) {
      memcpy(&v9,v13,0x1420);
      v77 = v53;
      v74 = v8;
      v76 = v52;
      v75 = v51;
      v65 = ((unsigned long *)a3)[0x2cc];
      v66 = ((unsigned long *)a3)[0x2cd];
      v67 = ((unsigned long *)a3)[0x2ce];
      v29 = SUB168(v28,0);
      v30 = SUB168(v28,8);
      v68 = v29;
      v69 = v30;
      v70 = ((unsigned long *)a3)[0x2d3];
      v71 = ((unsigned long *)a3)[0x2d4];
      *(unsigned __int128 *)v72 = *(char (*)[16])((long)a3 + 0x16a8);
      *(unsigned __int128 *)v73 = *(char (*)[16])((long)a3 + 0x16b8);
      v64 = v3 & 1;
      v62 = v23;
      v63 = v19;
      (*((void **)a2)[8])((long)a0 + 0x1568,a1,&v9,a4);
      ((char *)a0)[0x1693] = v2;
      *(unsigned int *)((long)a0 + 0x168f) = v1;
      ((unsigned long *)a0)[0x2b0] = v11;
      ((unsigned long *)a0)[0x2b1] = v54;
      ((unsigned long *)a0)[0x2b2] = v55;
      v31 = SUB168(v24,0);
      v32 = SUB168(v24,8);
      ((unsigned long *)a0)[0x2ca] = v31;
      ((unsigned long *)a0)[0x2cb] = v32;
      memcpy(a0,v6,0x1420);
      ((char *)a0)[0x1678] = v18;
      memcpy((void *)((long)a0 + 0x1420),v7,0x138);
      v33 = SUB168(v27,0);
      v34 = SUB168(v27,8);
      ((unsigned long *)a0)[0x2cc] = v33;
      ((unsigned long *)a0)[0x2cd] = v34;
      ((char *)a0)[0x1679] = v5;
      ((unsigned long *)a0)[0x2b3] = *(unsigned long *)v56;
      ((unsigned long *)a0)[0x2b4] = *(unsigned long *)&v56[8];
      ((unsigned long *)a0)[0x2b5] = v57;
      ((unsigned long *)a0)[0x2ab] = v20;
      ((unsigned long *)a0)[0x2ac] = v21;
      *(unsigned long *)((long)a0 + 0x167a) = v8;
      *(unsigned long *)((long)a0 + 0x1682) = CONCAT35(v52,v51);
      *(unsigned long *)((long)a0 + 0x1687) = CONCAT53(v53,v52);
      v20 = ((unsigned long *)a3)[0x2bd];
      v21 = ((unsigned long *)a3)[0x2be];
      v25 = ((unsigned long *)a3)[0x2bf];
      ((unsigned long *)a0)[0x2bd] = ((unsigned long *)a3)[700];
      ((unsigned long *)a0)[0x2be] = v20;
      ((unsigned long *)a0)[0x2bf] = v21;
      ((unsigned long *)a0)[0x2c0] = v25;
      v25 = ((unsigned long *)a3)[0x2b9];
      v20 = ((unsigned long *)a3)[0x2ba];
      v21 = ((unsigned long *)a3)[699];
      *(unsigned long *)((long)a0 + 0x15c8) = ((unsigned long *)a3)[0x2b8];
      ((unsigned long *)a0)[0x2ba] = v25;
      ((unsigned long *)a0)[699] = v20;
      ((unsigned long *)a0)[700] = v21;
      v24 = *(char (*)[16])((long)a3 + 0x1600);
      v27 = *(char (*)[16])((long)a3 + 0x1610);
      v28 = *(char (*)[16])((long)a3 + 0x1620);
      v26 = *(char (*)[16])((long)a3 + 0x1630);
      ((unsigned long *)a0)[0x2c9] = ((unsigned long *)a3)[0x2c8];
      *(char (*)[16])((long)a0 + 0x1628) = v28;
      *(char (*)[16])((long)a0 + 0x1638) = v26;
      *(char (*)[16])((long)a0 + 0x1608) = v24;
      *(char (*)[16])((long)a0 + 0x1618) = v27;
      ((long **)a0)[0x2b6] = v23;
      ((unsigned long *)a0)[0x2b7] = v19;
      ((unsigned char *)a0)[0x15c0] = v3;
      *(unsigned int *)((long)a0 + 0x15c1) = *(unsigned int *)((long)a3 + 0x15b9);
      ((unsigned int *)a0)[0x571] = ((unsigned int *)a3)[0x56f];
      ((long *)a0)[0x2ce] = v22;
      v17 = *v12[0];
      *v12[0] = v17 + -1;
      LORelease();
      if (v17 != 1) { // branch-flip
        v17 = *v15[0];
        *v15[0] = v17 + -1;
        LORelease();
      }
      else {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v12);
        v17 = *v15[0];
        *v15[0] = v17 + -1;
        LORelease();
      }
      if (v17 != 1) { // branch-flip
        v17 = *v16;
        *v16 = v17 + -1;
        LORelease();
      }
      else {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v15);
        v17 = *v16;
        *v16 = v17 + -1;
        LORelease();
      }
      if (v17 != 1) { // branch-flip
        v17 = *v14;
        *v14 = v17 + -1;
        LORelease();
        if (v17 != 1)
          return;
      }
      else {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&v16);
        v17 = *v14;
        *v14 = v17 + -1;
        LORelease();
        if (v17 != 1)
          return;
      }
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&v14);
      return;
    }
  }
  (*(void *)SoftwareBreakpoint(1,0x1024455e0))(); // jump-as-call
  return;
}
