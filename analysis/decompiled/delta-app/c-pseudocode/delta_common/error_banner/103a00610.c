// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::error_banner::CountdownTooltip>::new
// Address: 0x103a00610; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs5_NtCs5yj3heXl1W2_12delta_common12error_bannerNtB5_16CountdownTooltip3new(void *a0,unsigned long a1,unsigned int a2,struct_163 *a3,void *a4) // return-dupe x2
{
  unsigned int v1; // w25
  unsigned int v2; // w26
  char v3 [16]; // q0 | stack - 0x88 | stack - 0x90 | x1:x0
  char v4 [32]; // stack - 0x138
  unsigned long v5; // d1 | stack - 0xd0
  unsigned long v6; // d8 | stack - 0xf0
  unsigned int v7; // stack - 0xb0
  unsigned long v8; // stack - 0x118 | x0
  long v9; // tmp_ldxn | x0 | x8
  long v10; // tmp_ldxn | x8
  unsigned long *v11; // x0
  unsigned long v12; // stack - 0x110 | x1
  unsigned long v13; // stack - 0x108 | x0 | x23
  unsigned int v14; // stack - 0x100 | w1 | w22
  void *v15; // stack - 0xf8 | x21 | x3
  long v16; // stack - 0xe8 | x24
  char v17 [16]; // q0 | stack - 0xe0
  unsigned long v18; // q1 | stack - 0xc8
  char v19 [16]; // q2 | stack - 0xc0
  unsigned int v20; // stack - 0xac
  char v21 [16]; // d1 | q0 | q1 | ram 0x1082984d8 | stack - 0xa8
  unsigned long v22; // d0 | q1 | stack - 0x98
  unsigned long v23; // d1 | d8 | stack - 0x90 | stack - 0xd0 | stack - 0xf0
  long v24; // q1 | stack - 0x88 | stack - 0xc8 | stack - 0xe8 | x24
  char v25 [16]; // q0 | q1 | q2 | stack - 0x80 | stack - 0xc0 | stack - 0xe0
  
  ((long *)a4)[0xad] = ((long *)a4)[0xad] + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCs5yj3heXl1W2_12delta_common12error_banner16CountdownTooltipEB1a_(v4,(long)a4 + 0x28);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v5,v4);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&v6,v4);
  v15 = a4;
  if ((v16 == -1) || (v9 = *(long *)(v16 + 8), *(long *)(v16 + 8) = v9 + 1, 0 <= v9)) {
    v1 = a3->field_0x0;
    v2 = a3->field_0x4;
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&v7,a3);
    v23 = v6;
    v24 = v16;
    memcpy(&v25,&v17,0x10);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v11 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8);
    if (v11) {
      *v11 = CONCAT44(v20,v7);
      v11[1] = *(unsigned long *)v21;
      v11[2] = *(unsigned long *)&v21[8];
      v11[3] = v22;
      *(unsigned long *)&v3[8] = v24;
      *(unsigned long *)v3 = v23;
      *(char (*)[16])&v11[4] = *(unsigned __int128 *)v3;
      *(char (*)[16])&v11[6] = *(unsigned __int128 *)v25;
      *(unsigned __int128 *)v3 = __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12new_observer(a4,v1,v2,v11,0x10975c898);
      v12 = SUB168(*(unsigned __int128 *)v3,8);
      v8 = SUB168(*(unsigned __int128 *)v3,0);
      v13 = a1;
      v14 = a2;
      if (v16 != -1) {
        v9 = *(long *)(v16 + 8);
        *(long *)(v16 + 8) = v9 + -1;
        LORelease();
        if (v9 == 1) {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,0x50,8);
        }
      }
      if (((long *)a4)[0x29]) // branch-flip
        v22 = *(unsigned long *)(((long *)a4)[0x28] + ((long *)a4)[0x29] * 8 + -8);
      else {
        v22 = 0;
      }
      v23 = v5;
      v24 = v18;
      memcpy(&v25,&v19,0x10);
      memcpy(&v21,&dat_1082984d8,0x10);
      v7 = 5;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(a4,&v7);
      __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCs5yj3heXl1W2_12delta_common12error_banner16CountdownTooltipEB19_(a0,(long)a4 + 0x28,v4,&v8);
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(a4);
      *(void **)((long)a0 + 0x20) = __RINvNtNtCsknDSj2gI8Pz_4gpui4view8any_view6renderNtNtCs5yj3heXl1W2_12delta_common12error_banner16CountdownTooltipEBO_;
      ((char **)a0)[5] = "delta_common::error_banner::CountdownTooltipthread scenario item filters excluded every item kind";
      ((unsigned long *)a0)[6] = 0x2c;
      __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(a3);
      v9 = a3->field_0x8;
      if (v9 == -1)
        return;
      v10 = *(long *)(v9 + 8);
      *(long *)(v9 + 8) = v10 + -1;
      LORelease();
      if (v10 != 1)
        return;
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,0x50,8);
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x40);
  }
  (*(void *)SoftwareBreakpoint(1,0x103a00830))(); // jump-as-call
  return;
}
