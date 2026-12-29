// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::tag_picker::TagPicker>::new
// Address: 0x1010c3d78; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs_NtCs8hsSsqM5tuH_9delta_app10tag_pickerNtB4_9TagPicker3new(struct_158 *a0,unsigned long *a1,char (*a2)[16],unsigned long a3,long *a4)
{
  unsigned long v1; // d0 | stack - 0x308
  char v2 [32]; // stack - 0x328
  unsigned long v3; // d1 | stack - 0x168
  char v4 [8]; // stack - 0x188
  unsigned long v5; // d0 | stack - 0x148
  long v6; // stack - 0x190 | x24
  long v7; // stack - 0x190 | tmp_ldxn | x24 | x8
  unsigned long *v8; // x0 | x21
  unsigned long *v9; // x0 | x26
  long v10; // stack - 0xc0 | tmp_ldxn | x27 | x8
  unsigned long v11; // q0
  unsigned long v12; // d1
  unsigned long v13; // q1
  long v14; // d8 | stack - 0xc8
  unsigned __int128 v15; // x1:x0
  unsigned long v16; // q0 | stack - 0x300
  char v17 [16]; // q1 | stack - 0x2f8
  unsigned long v18; // stack - 0x1f0
  unsigned long v19; // stack - 0x1e8
  long v20; // stack - 0x180 | x0
  unsigned long v21; // q1 | stack - 0x160
  char v22 [16]; // q2 | stack - 0x158
  char v23 [16]; // d1 | q0 | q1 | ram 0x107bba850 | stack - 0x140
  unsigned long v24; // d0 | q1 | stack - 0x130
  unsigned long v25; // d1 | stack - 0x128 | stack - 0x168
  unsigned long v26; // q1 | stack - 0x120 | stack - 0x160
  char v27 [16]; // q2 | stack - 0x118 | stack - 0x158
  char v28 [16]; // q1 | stack - 0x108
  char v29 [16]; // q0 | stack - 0xf8
  unsigned long v30; // d0 | stack - 0x308 | stack - 0xe8
  unsigned long v31; // q0 | stack - 0x300 | stack - 0xe0
  char v32 [16]; // q1 | stack - 0x2f8 | stack - 0xd8
  long v33; // d8 | stack - 0xc8
  long v34; // stack - 0xc0 | x27
  char v35 [16]; // q0 | stack - 0xb8
  unsigned long *v36; // stack - 0xa8 | x0 | x21
  unsigned long *v37; // stack - 0xa0 | x0 | x26
  unsigned long v38; // stack - 0x98
  char v39; // stack - 0x90
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v8 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8);
  if (v8) {
    v8[1] = 1;
    *(char *)&v8[2] = 0;
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v1,a1);
    v14 = a4[1];
    v10 = a4[2];
    if (v10 != -1) {
      v7 = *(long *)(v10 + 8);
      *(long *)(v10 + 8) = v7 + 1;
      if (v7 < 0) {
        (*(void *)SoftwareBreakpoint(1,0x1010c4030))(); // jump-as-call, return-dupe
        return;
      }
    }
    *v8 = 2;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v9 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8);
    if (v9) {
      *v9 = 1;
      v9[1] = 1;
      *(char *)&v9[2] = 0;
      v30 = v1;
      v31 = v16;
      memcpy(&v32,&v17,0x10);
      *(unsigned __int128 *)v35 = *(char (*)[16])&a4[3];
      v7 = *a4;
      *(long *)(v7 + 0x568) = *(long *)(v7 + 0x568) + 1;
      __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveINtCs799Gla8eRxL_6picker6PickerNtNtCs8hsSsqM5tuH_9delta_app10tag_picker17TagPickerDelegateEEB1F_(v2,v7 + 0x28);
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v3,v2);
      __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v4,v2);
      v5 = 0;
      *(unsigned __int128 *)v23 = ZEXT816(8);
      v24 = 0;
      v25 = 1;
      v26 = 0;
      *(unsigned __int128 *)v27 = *a2;
      *(unsigned __int128 *)v28 = a2[1];
      *(unsigned __int128 *)v29 = a2[2];
      v36 = v8;
      v37 = v9;
      v38 = 0;
      v39 = 0;
      v6 = v7;
      v33 = v14;
      v34 = v10;
      __RNvMs_Cs799Gla8eRxL_6pickerINtB4_6PickerNtNtCs8hsSsqM5tuH_9delta_app10tag_picker17TagPickerDelegateE3newBG_(&v1,&v5,1,a3,&v6);
      v18 = 0x420c000000000001;
      v19 = 0x41c8000000000001;
      if (v20 != -1) {
        v10 = *(long *)(v20 + 8);
        *(long *)(v20 + 8) = v10 + -1;
        LORelease();
        if (v10 == 1) {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,0x50,8);
        }
      }
      if (*(long *)(v7 + 0x148)) // branch-flip
        v24 = *(unsigned long *)(*(long *)(v7 + 0x140) + *(long *)(v7 + 0x148) * 8 + -8);
      else {
        v24 = 0;
      }
      v25 = v3;
      v26 = v21;
      memcpy(&v27,&v22,0x10);
      memcpy(&v23,&dat_107bba850,0x10);
      v5 = CONCAT44(((unsigned int *)&v5)[1],5);
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v7,&v5);
      __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertINtCs799Gla8eRxL_6picker6PickerNtNtCs8hsSsqM5tuH_9delta_app10tag_picker17TagPickerDelegateEEB1E_(&v5,v7 + 0x28,v2,&v1);
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v7);
      v15 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8hsSsqM5tuH_9delta_app10tag_picker9TagPickerE9subscribeINtCs799Gla8eRxL_6picker6PickerNtBV_17TagPickerDelegateENtNtBa_6window12DismissEventNCNvMs_BV_BT_3news_0EBX_(a4,&v5);
      v11 = a1[1];
      v12 = a1[2];
      v13 = a1[3];
      a0->field_0x98 = *a1;
      a0->field_0xa0 = v11;
      a0->field_0xa8 = v12;
      a0->field_0xb0 = v13;
      a0->field_0xb8 = v5;
      a0->field_0xc0 = *(unsigned long *)v23;
      a0->field_0xc8 = *(unsigned long *)&v23[8];
      a0->field_0xd0 = v24;
      a0->field_0x0 = 2;
      a0->field_0xd8 = v8;
      a0->field_0xe0 = SUB168(v15,0);
      a0->field_0xe8 = SUB168(v15,8);
      return;
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
  (*(void *)SoftwareBreakpoint(1,0x1010c4030))();
  return;
}
