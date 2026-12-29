// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_headless::build_turn_observer
// Address: 0x1019297f8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCsltTK35yF6pL_14delta_headless19build_turn_observer(struct_62 *a0,void *a1,void *a2,unsigned long a3,unsigned long a4,unsigned long a5,void *a6)
{
  long v1; // x10
  long v2; // x12 | x9
  bool v3; // tmp
  char v4 [16]; // q0 | q1 | q2 | ram 0x107d96e80 | ram 0x1095c8c70 | stack - 0x2af8 | stack - 0x2b00 | stack - 0x7e90 | x1:x0
  char v5 [5152]; // stack - 0x54e8
  char v6 [5168]; // stack - 0x6918
  char v7 [3600]; // stack - 0x7e70
  char v8 [312]; // stack - 0x6a50
  undefined8 v9; // stack - 0x2b60
  char v10 [32]; // stack - 0x14a8
  char v11 [8]; // stack - 0x2b08
  char v12 [8]; // stack - 0x14c8
  unsigned int v13 [2]; // stack - 0x1488
  char v14 [5168]; // stack - 0x3f90
  unsigned long v15; // stack - 0x2ae8
  unsigned long *v16; // stack - 0x40c8 | x0
  unsigned long *v17; // x0 | x1 | x20 | x8 | x9
  long *v18; // x0 | x26
  char (*v19)[16]; // x0 | x24
  char (*v20)[16]; // x0 | x25
  void *v21; // x0 | x20
  unsigned long v22; // x22 | x8
  long v23; // x12 | x9
  unsigned long v24; // x22 | x8
  unsigned int v25; // w23
  char (*v26)[16]; // x0 | x25
  long v27; // stack - 0x2b00 | tmp_ldxn | x26 | x8
  char *v28; // x27
  long v29; // xzr
  char v30 [16]; // d0 | q0
  unsigned long v31; // d1
  char v32 [16]; // q1
  unsigned long v33; // q1
  char v34 [16]; // q2
  char v35 [16]; // q4
  unsigned long v36; // stack - 0x7060
  unsigned long v37; // stack - 0x40c0
  undefined8 v38; // stack - 0x2b58
  unsigned long v39; // stack - 0x2b50
  long v40; // stack - 0x2b28 | x0 | x25
  long v41; // stack - 0x2b20 | x1 | x26
  unsigned long v42; // stack - 0x2b18 | x22 | x3
  unsigned long v43; // stack - 0x2b10 | stack - 0x7e78 | x10 | x2
  long v44; // stack - 0x2b00 | x8
  unsigned long v45; // stack - 0x2af8
  unsigned long v46; // stack - 0x2af0 | x8
  void *v47; // stack - 0x2ae0
  void *v48; // stack - 0x14d0 | x19 | x5
  long v49; // stack - 0x14c0 | x0
  char v50 [16]; // q0 | q2 | ram 0x107d96e80 | stack - 0x1480 | stack - 0x7e90
  unsigned long v51; // d0 | stack - 0x1470
  
  v36 = 0;
  __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v5);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v17 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,8);
  if (v17) { // branch-flip
    v28 = v5;
    *v17 = a5;
    v16 = v17;
    v37 = 0x1095c9538;
    memcpy(v6,v5,0x1430);
    v18 = (long *)(*dat_1099fcff8)();
    if (*(char *)&v18[2] != '\x01') goto label_1019299b8;
    v40 = *v18;
    v41 = v18[1];
  }
  else {
    v18 = (long *)__RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,8);
label_1019299b8:
    *(unsigned __int128 *)v4 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v41 = SUB168(*(unsigned __int128 *)v4,8);
    v40 = SUB168(*(unsigned __int128 *)v4,0);
    v18[1] = v41;
    *(char *)&v18[2] = 1;
  }
  *v18 = v40 + 1;
  memcpy(v7,a1,0x1420);
  memcpy(v8,a2,0x138);
  memcpy(v5,v7,0x2988);
  memcpy(&v4,&dat_1095c8c70,0x10);
  *(char (*)[16])&v28[0x29a0] = dat_1095c8c60;
  v9 = 0;
  v38 = 8;
  v39 = 0;
  *(char (*)[16])&v28[0x29b0] = *(unsigned __int128 *)v4;
  ((long *)a6)[0xad] = ((long *)a6)[0xad] + 1;
  v27 = ((long *)a6)[9];
  v42 = a4; // branch-flip
  v43 = a3;
  if (*(long *)(v27 + 0x10)) {
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock19lock_exclusive_slow(v27 + 0x10);
    v24 = *(unsigned long *)(v27 + 0x28);
    v22 = *(unsigned int *)(v27 + 0x30);
    if (v24 <= v22) {
label_1019299f8:
      if (0xfffffffe < v24)
        __RINvNtCs82bWklYMk3w_3std9panicking11begin_panicReEB4_("SlotMap is fullworktree not foundfile-backed buffer inode must have a file pathdeltadb::client",0xf,0x1095c9568); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      if (v24 == *(unsigned long *)(v27 + 0x18))
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc2RcDG1_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTRL2_DNtNtB1b_3any3AnyEL_NtNtCsknDSj2gI8Pz_4gpui6window13DispatchPhaseQL1_NtB2b_6WindowQL0_NtNtB2d_3app3AppEEp6OutputuEL_EE8grow_oneB2d_(v27 + 0x18);
      v17 = (unsigned long *)(*(long *)(v27 + 0x20) + v24 * 0x10);
      v25 = 1;
      *v17 = 1;
      *(unsigned int *)&v17[1] = 1;
      *(unsigned long *)(v27 + 0x28) = v24 + 1;
      *(int *)(v27 + 0x30) = (int)v24 + 1;
      goto label_101929a3c;
    }
  }
  else {
    *(long *)(v27 + 0x10) = 8;
    v24 = *(unsigned long *)(v27 + 0x28);
    v22 = *(unsigned int *)(v27 + 0x30);
    if (v24 <= v22) goto label_1019299f8;
  }
  v17 = (unsigned long *)(*(long *)(v27 + 0x20) + v22 * 0x10);
  v25 = *(unsigned int *)&v17[1] | 1;
  *(unsigned int *)(v27 + 0x30) = *(unsigned int *)v17;
  *v17 = 1;
  *(unsigned int *)&v17[1] = v25;
  v24 = v22;
label_101929a3c:
  v26 = (char (*)[16])&v9;
  *(int *)(v27 + 0x34) = *(int *)(v27 + 0x34) + 1;
  v18 = (long *)(v27 + 0x10);
  if (*v18 == 8) {
    *v18 = v29;
    goto label_101929a60;
  }
label_101929d54:
  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock21unlock_exclusive_slow(v18,0);
label_101929a60:
  memcpy(&v4,&dat_107d96e80,0x10);
  v27 = ((long *)a6)[9];
  while( true ) {
    v23 = *(long *)(v27 + 8);
label_101929a70:
    if (v23 != -1) {
      if (0 <= v23) goto label_101929a7c;
      v15 = 0x1095c9060;
      v47 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsltTK35yF6pL_14delta_headless;
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x109379724,&v15,0x1095c9070);
      goto label_101929d30;
    }
    InstructionSynchronizationBarrier();
  }
label_101929a7c:
  v1 = v23 + 1;
  v2 = *(long *)(v27 + 8);
  v3 = v2 != v23;
  v23 = v2;
  if (v3) goto label_101929a70;
  *(long *)(v27 + 8) = v1;
  *(unsigned int *)&v28[0x29e0] = v25;
  *(unsigned int *)&v28[0x29e4] = v24;
  *(char (*)[16])&v28[0x29f0] = dat_107d96e80;
  v44 = v27;
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v10,v11);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v12,v11);
  v48 = a6;
  memcpy(v13,v5,0x1420);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v19 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x60,8);
  if (v19) { // branch-flip
    *(unsigned long *)&v30[8] = 1;
    *(unsigned long *)v30 = 1;
    v31 = *(unsigned long *)v26[2];
    v33 = ((unsigned long *)v26[2])[1];
    v34 = v26[3];
    v35 = *v26;
    v19[2] = v26[1];
    *(unsigned long *)v19[3] = v31;
    *(unsigned long *)&v19[3][8] = v33;
    v32 = v26[4];
    v19[4] = v34;
    v19[5] = v32;
    *v19 = *(unsigned __int128 *)v30;
    v19[1] = v35;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v20 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1440,8);
    if (v20) {
      *(unsigned long *)*v20 = 1;
      ((unsigned long *)*v20)[1] = 1;
      memcpy(&v20[1],v14,0x1430);
      __RNvMs0_NtCs9gzNNEMJy83_12delta_runner4turnNtB5_18ThreadTurnObserver3new(&v15,v13,&v16,a3,v19,0x1095c8d38,v20,0x1095c8d78);
      if (v49 != -1) {
        v27 = *(long *)(v49 + 8);
        *(long *)(v49 + 8) = v27 + -1;
        LORelease();
        if (v27 == 1) {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,0x50,8);
        }
      }
      if (((long *)a6)[0x29]) // branch-flip
        v51 = *(unsigned long *)(((long *)a6)[0x28] + ((long *)a6)[0x29] * 8 + -8);
      else {
        v51 = 0;
      }
      *(unsigned long *)&v28[0x4080] = *(unsigned long *)&v28[0x4040];
      *(unsigned long *)&v28[0x4088] = *(unsigned long *)&v28[0x4048];
      *(char (*)[16])&v28[0x4090] = *(char (*)[16])&v28[0x4050];
      memcpy(&v50,&v4,0x10);
      v13[0] = 5;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(a6,v13);
      *(unsigned long *)&v4[8] = v45;
      *(unsigned long *)v4 = v44;
      *&a0->field_0x8 = *(unsigned __int128 *)v4;
      a0->field_0x18 = v46;
      __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map8EntityIduNtCs6jCfxCDgVeX_10rustc_hash13FxBuildHasherE6insertCsltTK35yF6pL_14delta_headless((long)a6 + 0x58,v25,v24);
      a0->field_0x0 = v25;
      a0->field_0x4 = v24;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v21 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1618,8);
      v26 = v20;
      if (v21) {
        memcpy(v21,&v15,0x1618);
        *(unsigned __int128 *)v4 = __RNvMs_NtCsbVEi6q7nGrQ_7slotmap9secondaryINtB4_12SecondaryMapNtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map8EntityIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtCs8Mbv00yxnRz_4core3any3AnyEL_EE6insertCsltTK35yF6pL_14delta_headless((long)a6 + 0x28,v25,v24,v21,0x1095c8bc8);
        v17 = SUB168(*(unsigned __int128 *)v4,8);
        if (SUB168(*(unsigned __int128 *)v4,0)) {
          if ((void *)*v17)
            (*(void *)*v17)();
          if (v17[1])
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(SUB168(*(unsigned __int128 *)v4,0),v17[1],v17[2]);
        }
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(a6);
        return;
      }
      goto label_101929d48;
    }
  }
  else {
label_101929d30:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x60);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x1440);
label_101929d48:
  v18 = (long *)__RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x1618);
  goto label_101929d54;
}
