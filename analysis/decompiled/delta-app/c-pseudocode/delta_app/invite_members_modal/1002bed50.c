// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::invite_members_modal::InviteMembersModal>::new_email_input
// Address: 0x1002bed50; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs_NtCs8hsSsqM5tuH_9delta_app20invite_members_modalNtB4_18InviteMembersModal15new_email_input(unsigned long a0,long *a1)
{
  char v1 [32]; // stack - 0x2e8
  unsigned long v2; // d1 | stack - 0x188
  char v3 [8]; // stack - 0x1a8
  unsigned int v4 [2]; // stack - 0x168
  long v5; // stack - 0x1b0 | x20
  char v6 [16]; // q0 | stack - 0x2c8
  long *v7; // stack - 0xd8 | x8
  long *v8; // stack - 0x90 | x0 | x21 | x8
  long v9; // stack - 0x1b0 | tmp_ldxn | x20 | x8
  long v10; // tmp_ldxn | x8
  long *v11; // x0 | x21
  long v12; // tmp_ldxn | x21 | x8 | x9
  char v13 [16]; // q0 | stack - 0x300
  long v14; // d8
  unsigned long v15; // stack - 0x2b8 | x8
  long v16; // stack - 0x1a0 | x0
  unsigned long v17; // q1 | stack - 0x180
  char v18 [16]; // q2 | stack - 0x178
  char v19 [16]; // q1 | ram 0x106fed610 | stack - 0x160
  unsigned long v20; // d0 | stack - 0x150
  unsigned long v21; // d1 | stack - 0x148 | stack - 0x188
  unsigned long v22; // q1 | stack - 0x140 | stack - 0x180
  char v23 [16]; // q2 | stack - 0x138 | stack - 0x178
  unsigned long v24; // stack - 0x2b8 | stack - 0xd0 | x8
  unsigned long v25; // stack - 0x88
  char v26 [8]; // q0 | stack - 0x2c8 | stack - 0xe0 | w8
  
  v14 = a1[1];
  v12 = a1[2];
  if (v12 != -1) {
    v9 = *(long *)(v12 + 8);
    *(long *)(v12 + 8) = v9 + 1;
    if (v9 < 0) {
      (*(void *)SoftwareBreakpoint(1,0x1002bef78))(); // jump-as-call, return-dupe
      return;
    }
  }
  v13 = *(char (*)[16])&a1[3];
  v9 = *a1;
  *(long *)(v9 + 0x568) = *(long *)(v9 + 0x568) + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtCs6PNnNduvsdy_10text_input9TextInputECs8hsSsqM5tuH_9delta_app(v1,v9 + 0x28);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v2,v1);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v3,v1);
  v5 = v9;
  __RNvMs2_Cs6PNnNduvsdy_10text_inputNtB5_9TextInput3new(v4,&v5);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v6,0x106fed6d0,0x10);
  if (0x19 <= v26[0]) {
    v10 = *v7;
    *v7 = v10 + -1;
    LORelease();
    if (v10 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&v7);
    }
  }
  memcpy(&v26,&v6,0x10);
  v24 = v15;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v11 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8);
  if (v11) {
    *v11 = 1;
    v11[1] = 1;
    v11[2] = v14;
    v11[3] = v12;
    *(char (*)[16])&v11[4] = v13;
    if ((v8) && (v12 = *v8, *v8 = v12 + -1, !(v12 + -1)))
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG1_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTRL2_NtCs6PNnNduvsdy_10text_input6CancelQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB29_3app3AppEEp6OutputuEL_E9drop_slowB1u_(&v8);
    v8 = v11;
    v25 = 0x10951b048;
    memcpy(v6,v4,0x118);
    if (v16 != -1) {
      v12 = *(long *)(v16 + 8);
      *(long *)(v16 + 8) = v12 + -1;
      LORelease();
      if (v12 == 1) {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,0x50,8);
      }
    }
    if (*(long *)(v9 + 0x148)) // branch-flip
      v20 = *(unsigned long *)(*(long *)(v9 + 0x140) + *(long *)(v9 + 0x148) * 8 + -8);
    else {
      v20 = 0;
    }
    v21 = v2;
    v22 = v17;
    memcpy(&v23,&v18,0x10);
    memcpy(&v19,&dat_106fed610,0x10);
    v4[0] = 5;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v9,v4);
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCs6PNnNduvsdy_10text_input9TextInputECs8hsSsqM5tuH_9delta_app(a0,v9 + 0x28,v1,v6);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v9);
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
  (*(void *)SoftwareBreakpoint(1,0x1002bef78))();
  return;
}
