// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::subthread_recovery::show_recovery_error
// Address: 0x100f1f7f8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs8hsSsqM5tuH_9delta_app18subthread_recovery19show_recovery_error(unsigned long a0,char *a1,unsigned long a2,unsigned long a3) // return-dupe x2
{
  char v1 [16]; // stack - 0xd8 | x1:x0
  unsigned long v2; // stack - 0x140 | x2 | x9
  char *v3; // stack - 0x118 | stack - 0xb8 | w8 | x0 | x19 | x8
  char *v4; // stack - 0x118 | stack - 0x120 | stack - 0xb8 | x1 | x21
  char v5 [16]; // q0 | stack - 0x128 | stack - 0xe0 | x8
  char v6; // stack - 0x41
  char v7; // stack - 0x131 | tmpzr | w8 | zr
  unsigned char v8; // stack - 0xb9 | w8
  unsigned long v9; // stack - 0xf0 | x0
  long *v10; // stack - 0xf8 | x0 | x19
  unsigned long v11; // stack - 0x128 | stack - 0x140 | x9
  long *v12; // x0 | x19
  char *v13; // x0 | x19
  long v14; // tmp_ldxn | x8
  char *v15; // stack - 0x130 | x8
  char *v16; // stack - 0x118 | stack - 0x120 | x1 | x21 | x8
  void *v17; // stack - 0x110 | x0
  char *v18; // sp | stack - 0x108
  void *v19; // stack - 0x100
  long *v20; // stack - 0xe8 | x1 | x8
  char *v21; // stack - 0x120 | stack - 0xd0 | x8
  char **v22; // stack - 0xb0 | x10 | x9
  unsigned char *v23; // d0 | stack - 0xa8 | x8
  unsigned long v24; // q0 | ram 0x1073975a8 | stack - 0xa0
  char *v25; // stack - 0x98
  unsigned long v26; // d0 | ram 0x1073975b0 | stack - 0x90
  unsigned long v27; // q0 | ram 0x1073975b8 | stack - 0x88
  char *v28; // stack - 0x80
  unsigned long v29; // stack - 0x78
  unsigned long v30; // d0 | ram 0x107811be8 | stack - 0x70
  unsigned long v31; // stack - 0x68
  char **v32; // stack - 0x60 | x9
  char *v33; // stack - 0x58 | x8
  unsigned long v34; // stack - 0x50
  
  v2 = a2;
  __RNvNtCsd3o7nXBhynO_6thread9worktrees34history_replay_diagnostic_metadata(&v3,&v2);
  v7 = v3 != (char *)0xffffffffffffffff;
  if (((bool)v7) && (__RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8hsSsqM5tuH_9delta_app(&v3), dat_109a3e0f8)) {
    v17 = __RNvXs4_Csd3o7nXBhynO_6threadNtB5_8ThreadIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v19 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    *(unsigned long *)&v1[8] = 0;
    *(unsigned long *)v1 = *(unsigned long *)&v5[8];
    *(unsigned __int128 *)v5 = *(unsigned __int128 *)v1 << 0x40;
    v28 = (char *)0x107bb8422;
    v29 = 0x1d;
    v32 = &v4;
    v31 = 0x107814a44;
    v3 = NULL;
    v22 = (char **)0x107bb8422;
    v23 = (unsigned char *)dat_1073975a0;
    v24 = dat_1073975a8;
    v25 = "crates/delta/src/subthread_recovery.rs";
    v26 = dat_1073975b0;
    v27 = dat_1073975b8;
    v30 = dat_107811be8;
    v33 = v5;
    v34 = 0x10953c088;
    v4 = a1;
    v18 = &v2;
    __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(&v6,&v3);
  }
  v15 = &v7;
  v11 = v2;
  v16 = a1;
  __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&v3,a0);
  if (!(int)v3) {
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&v3);
    v13 = (char *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs8hsSsqM5tuH_9delta_app(0x107812e10,0xf,&v3);
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v11);
    v3 = v13;
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v3);
    return;
  }
  v18 = (unsigned long *)v23;
  v19 = (void *)v24;
  v4 = v3;
  v17 = (void *)v22;
  *(unsigned long *)&v5[8] = v11;
  *(unsigned long *)v5 = (unsigned long)v15;
  v21 = v16;
  v12 = (long *)__RNvMNtNtCsknDSj2gI8Pz_4gpui3app13async_contextNtB2_8AsyncApp3app(a3);
  v10 = v12;
  *(unsigned __int128 *)v1 = __RNvMNtCsknDSj2gI8Pz_4gpui3appNtB2_7AppCell10borrow_mut(&v12[2],0x109561f20);
  v20 = SUB168(*(unsigned __int128 *)v1,8);
  v9 = SUB168(*(unsigned __int128 *)v1,0);
  v8 = 0;
  v3 = v5;
  v22 = &v4;
  v23 = &v8;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v9,&v4,0x107812b1e,0x16,&v3,0x109562508);
  if (!(v8 & 1))
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109561f78); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  if (*(unsigned long *)v5)
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop((unsigned long)v5 | 8);
  __RNvXs_NtCsbVEi6q7nGrQ_7slotmap5basicINtB4_4SlotINtNtNtCs8Mbv00yxnRz_4core4sync6atomic6AtomicjEENtNtNtBQ_3ops4drop4Drop4dropCsknDSj2gI8Pz_4gpui(&v9);
  *v20 = *v20 + 1;
  v14 = *v12;
  *v12 = v14 + -1;
  if (!(v14 + -1))
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCsknDSj2gI8Pz_4gpui3app7AppCellE9drop_slowBH_(&v10);
  __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v4);
  if (v17 == (void *)0xffffffffffffffff)
    return;
  v14 = *(long *)&v17[8];
  *(long *)&v17[8] = v14 + -1;
  LORelease();
  if (v14 != 1)
    return;
  DataMemoryBarrier(2,1);
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,0x50,8);
  return;
}
