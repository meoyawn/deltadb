// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: local_turns::report_global_rules_error
// Address: 0x1015d7ea4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCsaMBZRxWanwt_11local_turns25report_global_rules_error(unsigned long a0,char (*a1)[16],unsigned long a2) // return-dupe x2
{
  char v1 [16]; // q0 | stack - 0x410 | x1 | x8
  char v2 [16]; // q1 | stack - 0x400 | x8 | x9
  unsigned long ***v3; // stack - 0x68
  unsigned long *v4; // stack - 0x50 | x8
  unsigned long ****v5; // stack - 0x2f0 | x8
  unsigned long ***v6; // stack - 0x1a0 | stack - 0x1c0
  char v7; // stack - 0x41
  unsigned long ***v8; // stack - 0x1a0 | stack - 0x1c0 | w8 | x22 | x9
  void *v9; // stack - 0x198 | stack - 0x2e8 | x21 | x8
  unsigned long v10; // d0 | ram 0x106fed580 | stack - 0x190
  unsigned long **v11; // stack - 0x2e0 | x8
  long v12; // tmp_ldxn | x8
  unsigned long **v13; // x0 | x19
  void *v14; // stack - 0x198 | stack - 0x2e8 | x21
  unsigned long ***v15; // stack - 0x1a0 | stack - 0x2f0 | x22
  void *v16; // stack - 0x2d8
  void *v17; // stack - 0x198 | stack - 0x1b8 | x0 | x10
  unsigned long v18; // d0 | stack - 0x190 | stack - 0x1b0
  unsigned long v19; // q0 | stack - 0x188 | stack - 0x1a8
  void *v20; // stack - 0x198 | x10 | x21 | x8
  unsigned long v21; // q0 | ram 0x106fed588 | stack - 0x188
  char *v22; // stack - 0x180
  unsigned long v23; // d0 | ram 0x107790180 | stack - 0x178
  unsigned long v24; // q0 | ram 0x107790188 | stack - 0x170
  unsigned long v25; // stack - 0x168
  unsigned long v26; // stack - 0x160
  unsigned long v27; // d0 | ram 0x107d9c4c0 | stack - 0x158
  unsigned long v28; // stack - 0x150
  unsigned long ****v29; // stack - 0x148 | x10
  unsigned long ***v30; // stack - 0x140 | x8
  unsigned long v31; // stack - 0x138
  unsigned long ***v32; // stack - 0x60 | x8
  unsigned long **v33; // stack - 0x58 | x8
  
  if (*(long *)*a1 != -1) { // branch-flip
    *(unsigned __int128 *)v1 = *a1;
    *(unsigned __int128 *)v2 = a1[1];
    if (dat_109a3e0f8) {
      v3 = (unsigned long ***)*(unsigned long *)&v1[8];
      v32 = (unsigned long ***)*(unsigned long *)v2;
      v4 = (unsigned long *)&v2[8];
      v5 = &v3;
      v9 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v11 = &v4;
      v16 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtNtB8_2io5error5ErrorNtB6_7Display3fmtCsaMBZRxWanwt_11local_turns;
      v6 = NULL;
      v25 = 0x107d9c55a;
      v26 = 0xb;
      v29 = (unsigned long ****)&v5;
      v28 = 0x109374573;
      v8 = NULL;
      v20 = (void *)0x107d9c55a;
      v10 = dat_106fed580;
      v21 = dat_106fed588;
      v22 = "crates/local_turns/src/local_turns.rs";
      v23 = dat_107790180;
      v24 = dat_107790188;
      v27 = dat_107d9c4c0;
      v30 = (unsigned long ***)&v6;
      v31 = 0x1095aa088;
      __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(&v7,&v8);
    }
    __RNvMNtCs9gzNNEMJy83_12delta_runner14read_utf8_fileNtB2_17ReadUtf8FileError12user_message(&v5,v1);
    __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECsaMBZRxWanwt_11local_turns(&v8,&v5,0x1095a60e0);
    if (*(unsigned long *)v1)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v1[8],*(unsigned long *)v1,1);
    if (2 <= (*(unsigned long *)&v2[8] & 3) - 2 && *(unsigned long *)&v2[8] & 3) {
      v9 = (void *)(*(unsigned long *)&v2[8] - 1);
      v5 = (unsigned long ****)CONCAT71(SUB87(v5,1),3);
      __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&v9);
    }
    v14 = v20;
    v15 = v8;
    memcpy(v1,&v10,0x120);
  }
  else {
    v14 = NULL;
    v15 = (unsigned long ***)0x2;
  }
  v5 = (unsigned long ****)v15;
  v9 = v14;
  memcpy(&v11,v1,0x120);
  __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&v8,a0);
  if (!(int)v8) {
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&v8);
    v13 = (unsigned long **)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECsaMBZRxWanwt_11local_turns("entity released  internal error: entered unreachable code",0xf,&v8);
    if (v15 != (unsigned long ***)0x2 || v14)
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs5yj3heXl1W2_12delta_common11ErrorReportECsaMBZRxWanwt_11local_turns(&v5);
    v8 = (unsigned long ***)v13;
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v8);
    return;
  }
  v18 = v10;
  v19 = v21;
  v6 = v8;
  v17 = v20;
  memcpy(&v8,&v5,0x130);
  v4 = (unsigned long *)((unsigned long)v4 & 0xffffffffffffff00);
  v32 = (unsigned long ***)&v6;
  v33 = &v4;
  v3 = (unsigned long ***)&v8;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a2,&v6,"thread_view::ThreadViewlocal_turns::LocalTurnsdelta_common::model_registry::LanguageModelRegistrydelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections",0x17,&v3,0x1095a4fc0);
  if (!((unsigned long)v4 & 1))
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1095a4d28); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  if ((((unsigned long)v8 & (unsigned long)v20) != 0xffffffffffffffff) && (v8 != (unsigned long ***)0x2 || v20))
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs5yj3heXl1W2_12delta_common11ErrorReportECsaMBZRxWanwt_11local_turns(&v8);
  __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v6);
  if (v17 == (void *)0xffffffffffffffff)
    return;
  v12 = *(long *)&v17[8];
  *(long *)&v17[8] = v12 + -1;
  LORelease();
  if (v12 != 1)
    return;
  DataMemoryBarrier(2,1);
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,0x50,8);
  return;
}
