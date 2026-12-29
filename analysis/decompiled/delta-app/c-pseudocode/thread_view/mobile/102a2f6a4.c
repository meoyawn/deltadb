// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread_view::mobile::MobileBottomBar>::toggle_control
// Address: 0x102a2f6a4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs0_NtCs8IpwkmZUuEM_11thread_view6mobileNtB5_15MobileBottomBar14toggle_control(void *a0,char (*a1)[16])
{
  char v1 [16]; // q0 | stack - 0x60 | x21 | x8
  long v2; // d0 | stack - 0x60 | tmp_ldxn | x21 | x8 | x9
  long v3; // tmp_ldxn | x8
  long *v4; // x8
  long v5; // x0 | x20 | x9
  char v6 [16]; // d0 | q0 | stack - 0x80
  unsigned long v7; // d1 | stack - 0x70
  unsigned long v8; // q1 | stack - 0x68
  char v9 [16]; // q1 | stack - 0x50 | x0
  unsigned long v10; // stack - 0x40 | x9
  
  v5 = ((long *)a0)[3];
  if (v5 == -1) {
    v2 = *(long *)*a1;
    *(unsigned __int128 *)v6 = *(char (*)[16])((long)*a1 + 8);
    v7 = *(unsigned long *)&a1[1][8];
    v8 = *(unsigned long *)a1[2];
    goto label_102a2f804;
  }
  *(unsigned __int128 *)v1 = *a1;
  *(unsigned __int128 *)v9 = a1[1];
  v10 = *(unsigned long *)a1[2];
  if (v5 != *(long *)*a1) { // branch-flip
    *(unsigned __int128 *)v6 = *(char (*)[16])((long)*a1 + 8);
    v7 = *(unsigned long *)&a1[1][8];
    v8 = *(unsigned long *)a1[2];
    v2 = *(unsigned long *)v1;
  }
  else {
    if (*(unsigned long *)v1 != 1) { // branch-flip
      if (!*(unsigned long *)v1) {
        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop((unsigned long)v1 | 8);
        if (*(unsigned long *)v9 != -1) {
          v2 = *(long *)(*(unsigned long *)v9 + 8);
          *(long *)(*(unsigned long *)v9 + 8) = v2 + -1;
          LORelease();
          if (v2 == 1) {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v9,0x50,8);
            v2 = -1;
            goto label_102a2f770;
          }
        }
      }
    }
    else if (((long *)*(unsigned long *)&v1[8]) && (v2 = *(long *)*(unsigned long *)&v1[8], *(long *)*(unsigned long *)&v1[8] = v2 + -1, !(v2 + -1)))
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1w_3app3AppEEp6OutputINtNtBO_6option6OptionINtNtB29_10entity_map6EntityNtNtCs8IpwkmZUuEM_11thread_view12model_picker11ModelPickerEEEL_E9drop_slowB3p_((unsigned long)v1 | 8);
    v2 = -1;
  }
label_102a2f770:
  if (v5 != 1) { // branch-flip
    if (!v5) {
      __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop((long)a0 + 0x20);
      v5 = ((long *)a0)[5];
      if (v5 != -1) {
        v3 = *(long *)(v5 + 8);
        *(long *)(v5 + 8) = v3 + -1;
        LORelease();
        if (v3 == 1) {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,0x50,8);
        }
      }
    }
  }
  else {
    v4 = *(long **)(unsigned long *)((long)a0 + 0x20);
    if ((v4) && (v5 = *v4, *v4 = v5 + -1, !(v5 + -1)))
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1w_3app3AppEEp6OutputINtNtBO_6option6OptionINtNtB29_10entity_map6EntityNtNtCs8IpwkmZUuEM_11thread_view12model_picker11ModelPickerEEEL_E9drop_slowB3p_((unsigned long *)((long)a0 + 0x20));
  }
label_102a2f804:
  ((long *)a0)[3] = v2;
  ((unsigned long *)a0)[4] = *(unsigned long *)v6;
  ((unsigned long *)a0)[5] = *(unsigned long *)&v6[8];
  ((unsigned long *)a0)[6] = v7;
  ((unsigned long *)a0)[7] = v8;
  return;
}
