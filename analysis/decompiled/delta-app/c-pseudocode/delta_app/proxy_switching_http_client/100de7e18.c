// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::proxy_switching_http_client::ProxySwitchingHttpClient>::set_proxy
// Address: 0x100de7e18; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCs8hsSsqM5tuH_9delta_app27proxy_switching_http_clientNtB2_24ProxySwitchingHttpClient9set_proxy(void *a0,char (*a1)[16]) // return-dupe x5
{
  long v1; // stack - 0x180 | x8
  long v2; // d2 | stack - 0x168 | x8
  unsigned long v3; // stack - 0x160 | stack - 0xd0 | x8
  unsigned long *v4; // stack - 0xc8 | x9
  unsigned long v5 [2]; // stack - 0xb8
  char v6; // stack - 0x31
  unsigned long v7; // stack - 0xa8
  long *v8 [2]; // stack - 0x178 | x8
  long v9; // tmp_ldxn | x8
  char (*v10)[16]; // x0 | x20
  unsigned long v11; // x1
  unsigned long v12; // x1
  long v13; // xzr
  char v14 [16]; // d0 | q0 | x1:x0
  unsigned long v15; // q2 | stack - 0x160 | x8
  unsigned long v16; // d3 | stack - 0x158
  unsigned long v17; // q3 | stack - 0x150
  unsigned long v18; // d1 | stack - 0x148
  unsigned long v19; // q1 | stack - 0x140
  unsigned long v20; // d2 | stack - 0x138
  unsigned long v21; // q2 | stack - 0x130
  unsigned long v22; // d3 | stack - 0x128
  unsigned long v23; // q3 | stack - 0x120
  unsigned long v24; // d4 | stack - 0x118
  unsigned long v25; // q4 | stack - 0x110
  unsigned long v26; // d2 | stack - 0x108
  unsigned long v27; // q2 | stack - 0x100
  unsigned long v28; // d1 | stack - 0xf8
  unsigned long v29; // q1 | stack - 0xf0
  unsigned long v30; // d2 | stack - 0xe8
  unsigned long v31; // q2 | stack - 0xe0
  unsigned long v32; // stack - 0xd8 | x9
  void *v33; // stack - 0xc0
  unsigned long v34; // stack - 0xa0
  unsigned long v35; // d0 | ram 0x1078017e0 | stack - 0x98
  unsigned long v36; // q0 | ram 0x1078017e8 | stack - 0x90
  char *v37; // stack - 0x88
  unsigned long v38; // d0 | ram 0x107801800 | stack - 0x80
  unsigned long v39; // q0 | ram 0x107801808 | stack - 0x78
  unsigned long v40; // stack - 0x70
  unsigned long v41; // stack - 0x68
  unsigned long v42; // d0 | ram 0x107811cb8 | stack - 0x60
  unsigned long v43; // stack - 0x58
  unsigned long **v44; // stack - 0x50 | x9
  unsigned long *v45; // stack - 0x48 | x8
  unsigned long v46; // stack - 0x40
  
  __RNvMNtNtCs7ec5LqtXY90_5tokio7runtime6handleNtB2_6Handle5enter(&v1);
  __RNvMCs77qQwMNtMHK_14reqwest_clientNtB2_13ReqwestClient20proxy_and_user_agent(&v2,a1,((unsigned long *)a0)[3],((unsigned long *)a0)[4]);
  if (v2 == 2) {
    v3 = v15;
    if (dat_109a3e0f8) {
      v4 = &v3;
      v33 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v5[0] = 0;
      v40 = 0x1078110fe;
      v41 = 0x26;
      v44 = &v4;
      v43 = 0x1078110c0;
      v7 = 0;
      v34 = 0x1078110fe;
      v35 = dat_1078017e0;
      v36 = dat_1078017e8;
      v37 = "crates/delta/src/proxy_switching_http_client.rs";
      v38 = dat_107801800;
      v39 = dat_107801808;
      v42 = dat_107811cb8;
      v45 = v5;
      v46 = 0x10953c088;
      __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(&v6,&v7);
    }
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v3);
    __RNvXs0_NtNtNtCs7ec5LqtXY90_5tokio7runtime7context7currentNtB5_15SetCurrentGuardNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v1);
    if (v1 == 2)
      return;
    goto label_100de7fd8;
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  *(unsigned __int128 *)v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xa8,8);
  v12 = SUB168(*(unsigned __int128 *)v14,8);
  v10 = SUB168(*(unsigned __int128 *)v14,0);
  if (v10) { // branch-flip
    *(unsigned long *)&v14[8] = 1;
    *(unsigned long *)v14 = 1;
    *(unsigned long *)v10[8] = v28;
    *(unsigned long *)&v10[8][8] = v29;
    *(unsigned long *)v10[9] = v30;
    *(unsigned long *)&v10[9][8] = v31;
    *(unsigned long *)v10[4] = v20;
    *(unsigned long *)&v10[4][8] = v21;
    *(unsigned long *)v10[5] = v22;
    *(unsigned long *)&v10[5][8] = v23;
    *(unsigned long *)v10[6] = v24;
    *(unsigned long *)&v10[6][8] = v25;
    *(unsigned long *)v10[7] = v26;
    *(unsigned long *)&v10[7][8] = v27;
    *v10 = *(unsigned __int128 *)v14;
    *(long *)v10[1] = v2;
    *(unsigned long *)&v10[1][8] = v15;
    *(unsigned long *)v10[10] = v32;
    *(unsigned long *)v10[2] = v16;
    *(unsigned long *)&v10[2][8] = v17;
    *(unsigned long *)v10[3] = v18;
    *(unsigned long *)&v10[3][8] = v19;
    a1 = v10;
    if (*(long *)((long)a0 + 0x50)) goto label_100de8050;
    *(long *)((long)a0 + 0x50) = 8;
    v9 = *((long **)a0)[0xb];
    *((long **)a0)[0xb] = v9 + -1;
    LORelease();
    if (v9 != 1) goto label_100de7fa8;
label_100de8074:
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtCs77qQwMNtMHK_14reqwest_client13ReqwestClientE9drop_slowCs8hsSsqM5tuH_9delta_app((long)a0 + 0x58);
    ((char (**)[16])a0)[0xb] = a1;
    if (*(long *)((long)a0 + 0x50) == 8) {
      *(long *)((long)a0 + 0x50) = v13;
label_100de7fc0:
      __RNvXs0_NtNtNtCs7ec5LqtXY90_5tokio7runtime7context7currentNtB5_15SetCurrentGuardNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v1);
      if (v1 == 2)
        return;
      goto label_100de7fd8;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xa8);
    v12 = v11;
label_100de8050:
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock19lock_exclusive_slow((long)a0 + 0x50,v12,0xffffffff);
    v9 = *((long **)a0)[0xb];
    *((long **)a0)[0xb] = v9 + -1;
    LORelease();
    if (v9 == 1) goto label_100de8074;
label_100de7fa8:
    ((char (**)[16])a0)[0xb] = a1;
    if (*(long *)((long)a0 + 0x50) == 8) {
      *(long *)((long)a0 + 0x50) = v13;
      goto label_100de7fc0;
    }
  }
  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock21unlock_exclusive_slow((long)a0 + 0x50,0);
  __RNvXs0_NtNtNtCs7ec5LqtXY90_5tokio7runtime7context7currentNtB5_15SetCurrentGuardNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v1);
  if (v1 == 2)
    return;
label_100de7fd8:
  if (!v1) {
    v9 = *v8[0];
    *v8[0] = v9 + -1;
    LORelease();
    if (v9 != 1)
      return;
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtNtCs7ec5LqtXY90_5tokio7runtime9scheduler14current_thread6HandleE9drop_slowBO_(v8);
    return;
  }
  v9 = *v8[0];
  *v8[0] = v9 + -1;
  LORelease();
  if (v9 != 1)
    return;
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtNtNtCs7ec5LqtXY90_5tokio7runtime9scheduler12multi_thread6handle6HandleE9drop_slowBQ_(v8);
  return;
}
