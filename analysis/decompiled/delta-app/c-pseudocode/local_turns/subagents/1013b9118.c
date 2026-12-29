// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <local_turns::subagents::SubagentRuntime>::retry_completion_merge
// Address: 0x1013b9118; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime22retry_completion_merge(void *a0,void *a1,long *a2)
{
  unsigned long v1; // d0 | stack - 0x11cc8 | x10
  char v2 [3104]; // stack - 0x11c80
  char v3 [16]; // q0 | stack - 0xf3f8
  unsigned long v4 [6]; // d0 | stack - 0x11cc8 | stack - 0xf390
  char v5 [16]; // stack - 0x11c90
  long v6; // tmp_ldxn | x21 | x8
  void *v7; // x0 | x22
  struct_86 *v8; // x0
  unsigned long v9; // x9
  long v10; // q0 | x24
  long v11; // d8
  unsigned char v12; // stack - 0x11cc0 | w10
  undefined7 v13; // stack - 0x11cbf
  char v14; // stack - 0x11cb8
  unsigned long v15; // stack - 0x11cb7 | x10
  unsigned int v16; // stack - 0x11caf
  long v17; // stack - 0x11ca8 | x9
  unsigned long v18; // stack - 0x11ca0 | x10
  unsigned long v19; // stack - 0x11c98 | x10 | x8
  unsigned long v20; // stack - 0x11060
  unsigned long v21; // d0 | stack - 0x11cc8 | stack - 0xf438
  unsigned long v22; // stack - 0x11c98 | stack - 0xf408 | x8
  char v23 [16]; // q2 | stack - 0xf3e8
  char v24 [16]; // q1 | stack - 0xf3d8
  unsigned long v25; // d0 | stack - 0xf3c8
  unsigned long v26; // q0 | stack - 0xf3c0
  unsigned long v27; // d0 | stack - 0xf3b8
  unsigned long v28; // q0 | stack - 0xf3b0
  unsigned long v29; // d2 | stack - 0xf3a8
  unsigned long v30; // q2 | stack - 0xf3a0
  unsigned long v31; // stack - 0xf398 | x9
  unsigned long v32; // stack - 0x11c98 | stack - 0xf360 | x8
  char v33 [16]; // q0 | stack - 0xd0 | stack - 0xf3f8
  char v34 [16]; // q2 | stack - 0xc0 | stack - 0xf3e8
  char v35 [16]; // q1 | stack - 0xb0 | stack - 0xf3d8
  unsigned long v36; // d0 | stack - 0xa0 | stack - 0xf3c8
  unsigned long v37; // q0 | stack - 0x98 | stack - 0xf3c0
  unsigned long v38; // d0 | stack - 0x90 | stack - 0xf3b8
  unsigned long v39; // q0 | stack - 0x88 | stack - 0xf3b0
  unsigned long v40; // d2 | stack - 0x80 | stack - 0xf3a8
  unsigned long v41; // q2 | stack - 0x78 | stack - 0xf3a0
  unsigned long v42; // stack - 0x70 | stack - 0xf398 | x9
  
  v20 = 0;
  __RNvMsh_NtCsd3o7nXBhynO_6thread9subagentsNtB5_22AttachedSubagentThread10runtime_id(&v1,a1);
  if (((long *)a0)[0x38]) {
    v9 = v18 ^ ((unsigned long)(v17 * 0x517cc1b727220a95) >> 0x3b | v17 * 0x2f9836e4e44152a0);
    v9 = v1 ^ (v9 * 0x517cc1b727220a95 >> 0x3b | v9 * 0x2f9836e4e44152a0);
    v9 = (unsigned long)v12 ^ (v9 * 0x517cc1b727220a95 >> 0x3b | v9 * 0x2f9836e4e44152a0);
    if (v12 != 1) { // branch-flip
      v9 = (v9 * 0x517cc1b727220a95 >> 0x3b | v9 * 0x2f9836e4e44152a0) ^ 0x14;
      v9 = CONCAT17(v14,v13) ^ (v9 * 0x517cc1b727220a95 >> 0x3b | v9 * 0x2f9836e4e44152a0);
      v9 = v15 ^ (v9 * 0x517cc1b727220a95 >> 0x3b | v9 * 0x2f9836e4e44152a0);
      v15 = v16;
    }
    else {
      v9 = CONCAT17(v14,v13) ^ (v9 * 0x517cc1b727220a95 >> 0x3b | v9 * 0x2f9836e4e44152a0);
    }
    v9 = v15 ^ (v9 * 0x517cc1b727220a95 >> 0x3b | v9 * 0x2f9836e4e44152a0);
    v9 = v19 ^ (v9 * 0x517cc1b727220a95 >> 0x3b | v9 * 0x2f9836e4e44152a0);
    if (__RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEE4findNCINvNtB8_3map14equivalent_keyBQ_BQ_B1Q_E0ECsaMBZRxWanwt_11local_turns((long)a0 + 0x1a8,v9 * 0x517cc1b727220a95,&v1)) {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(a1);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns((long)a1 + 0x1420); // tail-call
      return;
    }
  }
  memcpy(v2,a1,0x2848);
  v21 = v1;
  v22 = v19;
  v11 = a2[1];
  v10 = a2[2];
  if ((v10 == -1) || (v6 = *(long *)(v10 + 8), *(long *)(v10 + 8) = v6 + 1, 0 <= v6)) {
    v6 = *a2;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v3,v6,0x109597570);
    v36 = v25;
    v37 = v26;
    v38 = v27;
    v39 = v28;
    v40 = v29;
    v41 = v30;
    memcpy(&v33,&v3,0x10);
    memcpy(&v34,&v23,0x10);
    v42 = v31;
    memcpy(&v35,&v24,0x10);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v7 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x11bd0,0x10);
    if (v7) { // branch-flip
      memcpy(v7,v2,0x2880);
      *(long *)((long)v7 + 0x2880) = v11;
      *(long *)((long)v7 + 0x2888) = v10;
      v10 = a2[4];
      *(long *)((long)v7 + 0x2890) = a2[3];
      *(long *)((long)v7 + 0x2898) = v10;
      memcpy((void *)((long)v7 + 0x28a0),v4,0xf328);
      *(char *)((long)v7 + 0x11bc8) = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v8 = (struct_86 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
      if (v8) {
        v8->field_0x0 = v7;
        v8->field_0x8 = 0x1095937b8;
        __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECsaMBZRxWanwt_11local_turns(v5,v6 + 0x298,v8,0x109593798,0x109597570);
        v4[0] = v1;
        v32 = v19;
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdINtNtCshe69um9x0vu_9scheduler8executor4TaskuEINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCsaMBZRxWanwt_11local_turns(v3,(long)a0 + 0x1a8,v4,v5);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECsaMBZRxWanwt_11local_turns(v3);
        return;
      }
    }
    else {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0x11bd0);
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  }
  (*(void *)SoftwareBreakpoint(1,0x1013b945c))(); // jump-as-call
  return;
}
