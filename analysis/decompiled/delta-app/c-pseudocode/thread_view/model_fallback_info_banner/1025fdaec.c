// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::model_fallback_info_banner
// Address: 0x1025fdaec; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs8IpwkmZUuEM_11thread_view26model_fallback_info_banner(char (*a0)[16],unsigned long a1,unsigned long a2) // return-dupe x2
{
  char v1 [16]; // q1
  char v2 [16]; // q0 | stack - 0xa8 | stack - 0xb0
  unsigned char v3 [8]; // stack - 0xf0 | w8
  unsigned char v4 [8]; // stack - 0xd8 | w8
  char *v5; // d0 | d1 | sp | stack - 0x60 | stack - 0x90 | x1
  unsigned char *v6; // stack - 0x50 | stack - 0xc0 | x23
  unsigned long v7; // stack - 0xa8
  long v8; // stack - 0x78 | x1
  long *v9 [2]; // stack - 0xd0 | x8
  long *v10 [2]; // stack - 0xe8 | x8
  long v11; // tmp_ldxn | x8
  void *v12; // stack - 0xb8
  unsigned long v13; // stack - 0xb0
  unsigned long v14; // d0 | stack - 0xa0
  unsigned long v15; // q0 | stack - 0x98
  char *v16; // d0 | d1 | stack - 0x60 | stack - 0x90
  void *v17; // q0 | q1 | stack - 0x58 | stack - 0x88
  unsigned char *v18; // stack - 0x50 | stack - 0x80 | x8
  unsigned long v19; // stack - 0x70 | x20
  unsigned long v20; // stack - 0x68 | x1
  void *v21; // q0 | q1 | stack - 0x58 | stack - 0x88 | x20
  unsigned char *v22; // stack - 0x50 | stack - 0x80 | stack - 0xc0 | x1 | x23 | x8
  void *v23; // stack - 0x48
  
  __RNvNtCs8IpwkmZUuEM_11thread_view14model_selector22abbreviated_model_name(v3,a1);
  __RNvNtCs8IpwkmZUuEM_11thread_view14model_selector22abbreviated_model_name(v4,a2);
  v12 = __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v6 = v4;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v5,0x109397868,&v6);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v7,v21,v22);
  if (v5)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v5,1);
  v6 = NULL;
  v12 = (void *)0x8;
  v13 = 0;
  v21 = __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v23 = __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v5 = v3;
  v22 = v4;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v8,0x109397877,&v5);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v5,v19,v20);
  if (v8)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v8,1);
  v16 = v5;
  v17 = v21;
  v18 = v22;
  *(unsigned long *)a0[2] = v14;
  *(unsigned long *)&a0[2][8] = v15;
  *(unsigned char **)a0[3] = v5;
  *(void **)&a0[3][8] = v21;
  *(unsigned char **)a0[4] = v22;
  *(unsigned long *)&v1[8] = (unsigned long)v12;
  *(unsigned long *)v1 = (unsigned long)v6;
  *(unsigned long *)&v2[8] = v7;
  *(unsigned long *)v2 = v13;
  *a0 = *(unsigned __int128 *)v1;
  a0[1] = *(unsigned __int128 *)v2;
  if (0x19 <= v4[0]) {
    v11 = *v9[0];
    *v9[0] = v11 + -1;
    LORelease();
    if (v11 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v9);
    }
  }
  if (v3[0] <= 0x18)
    return;
  v11 = *v10[0];
  *v10[0] = v11 + -1;
  LORelease();
  if (v11 != 1)
    return;
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v10);
  return;
}
