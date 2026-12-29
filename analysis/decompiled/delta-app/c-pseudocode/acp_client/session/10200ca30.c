// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <acp_client::session::Entry<acp_client::agent_connections::ForegroundWork>>::deliver
// Address: 0x10200ca30; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs1_NtCslNuI3ivjBNK_10acp_client7sessionINtB5_5EntryNtNtB7_17agent_connections14ForegroundWorkE7deliverCskBvt0J3yUNa_11acp_harness(long *a0,long *a1,unsigned long a2)
{
  long v1; // x24 | x9
  long v2; // x19 | x23 | x24
  unsigned long v3; // tmp
  long v4; // d0 | stack - 0x768
  char v5 [512]; // stack - 0x968
  char v6 [648]; // stack - 0x2e8
  unsigned long v7; // stack - 0x310 | x8
  unsigned long *v8; // x0
  long v9; // stack - 0x980 | x10 | x8 | x9
  long *v10; // x28 | x8
  long v11; // stack - 0x2f8 | x21
  long v12; // stack - 0x2f0 | x22
  long *v13; // x25 | x28
  unsigned long v14; // x26
  long v15; // x1 | x27
  long *v16; // x28
  long v17; // d0 | tmp_ldxn | x8
  long v18; // q0 | stack - 0x760
  long v19; // d1 | stack - 0x758
  long v20; // q1 | stack - 0x750
  long v21; // d0 | stack - 0x748
  long v22; // q0 | stack - 0x740
  long v23; // stack - 0x308 | x23 | x24
  long v24; // stack - 0x300 | x23 | x24
  long v25; // stack - 0x2f8 | x21
  long v26; // stack - 0x2f0 | x22
  
  v1 = *a1;
  v2 = a1[1];
  if (v1 != -1) { // branch-flip
    v11 = a1[2];
    v12 = a1[3];
    if (v1 == 0xd) {
      __RNvNtCslNuI3ivjBNK_10acp_client7session10config_ids(&v4,v11,v12);
      v9 = a0[3];
      if (v9) {
        v15 = a0[5];
        if (v15) {
          v13 = (long *)a0[2];
          v16 = &v13[1];
          v17 = *v13;
          v14 = CONCAT17(-(0 <= v17),CONCAT16(-('\0' <= (char)((unsigned long)v17 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v17 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v17 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v17 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v17 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v17 >> 8)),-('\0' <= (char)v17)))))))) & 0x8080808080808080;
          do {
            while (!v14) {
              v10 = &v16[1];
              v17 = *v16;
              v13 = &v13[-0x10];
              v14 = CONCAT17(-(0 <= v17),CONCAT16(-('\0' <= (char)((unsigned long)v17 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v17 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v17 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v17 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v17 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v17 >> 8)),-('\0' <= (char)v17)))))))) & 0x8080808080808080;
              v16 = v10;
            }
            v3 = (v14 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v14 >> 7 & 0xff00ff00ff00ff) << 8;
            v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
            v8 = (unsigned long *)((long)v13 + (LZCOUNT(v3 >> 0x20 | v3 << 0x20) & 0x78U) * -2 + -0x10);
            v10 = (long *)*v8;
            v17 = *v10;
            *v10 = v17 + -1;
            LORelease();
            if (v17 == 1) {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v8);
            }
            v14 = v14 - 1 & v14;
            v15 -= 1;
          } while (v15);
        }
        v15 = v9 * 0x11 + 0x19;
        if (v15)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a0[2] + v9 * -0x10 + -0x10,v15,8);
      }
      a0[2] = v4;
      a0[3] = v18;
      a0[4] = v19;
      a0[5] = v20;
      a0[6] = v21;
      a0[7] = v22;
    }
    memcpy(v5,&a1[4],0x200);
    v7 = 0x8000000000000000;
    v24 = v2;
    v23 = v1;
  }
  else {
    v24 = a1[2];
    v11 = a1[3];
    v12 = a1[4];
    v7 = 0x8000000000000001;
    v23 = v2;
  }
  v1 = *a0;
  v2 = a0[1];
  v9 = *(long *)(v2 + 0x10);
  v25 = v11;
  v26 = v12;
  memcpy(v6,v5,0x200);
  (**(void **)(v2 + 0x28))(&v4,v1 + (v9 - 1U & 0xfffffffffffffff0U) + 0x10,&v7);
  __RNvMs2_NtCslNuI3ivjBNK_10acp_client14dispatch_queueINtB5_14DispatchSenderNtNtB7_17agent_connections14ForegroundWorkE4sendCskBvt0J3yUNa_11acp_harness(a2,&v4);
  return;
}
