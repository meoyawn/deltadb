// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::avatar_group::AvatarGroup>::tooltip::<gpui::window::ElementId>
// Address: 0x103a1ca24; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RINvMs_NtCs5yj3heXl1W2_12delta_common12avatar_groupNtB5_11AvatarGroup7tooltipNtNtCsknDSj2gI8Pz_4gpui6window9ElementIdEB7_(void *a0,void *a1,struct_47 *a2,char (*a3)[16])
{
  long v1; // tmp_ldxn | x8
  unsigned long v2; // d0 | stack - 0x60 | x8
  unsigned long v3; // q1 | stack - 0x48 | x8
  long *v4; // x8
  unsigned long *v5; // x0 | x21
  long v6; // x23
  unsigned long v7; // d0 | stack - 0x80
  char v8 [16]; // q0 | stack - 0x58
  unsigned long v9; // q0 | stack - 0x78
  char v10 [16]; // q1 | stack - 0x70
  unsigned long v11; // d1 | stack - 0x70
  unsigned long v12; // q1 | stack - 0x68
  unsigned long v13; // q0 | stack - 0x58
  unsigned long v14; // d1 | stack - 0x50
  
  v7 = a2->field_0x0;
  v9 = a2->field_0x8;
  v10 = *&a2->field_0x10;
  v2 = a2->field_0x20;
  v8 = *a3;
  v3 = *(unsigned long *)a3[1];
  if (((long *)a1)[0x22] != -1) {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsknDSj2gI8Pz_4gpui6window9ElementIdECs5yj3heXl1W2_12delta_common((long)a1 + 0xe8);
    v6 = ((long *)a1)[0x24];
    if (v6) {
      v5 = (unsigned long *)(((long *)a1)[0x23] + 0x40);
      do {
        if (v5[-8] != -2)
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs5yj3heXl1W2_12delta_common12avatar_group15AvatarGroupItemEBF_(&v5[-8]);
        if (0x19 <= *(unsigned char *)&v5[-4]) {
          v4 = (long *)v5[-3];
          v1 = *v4;
          *v4 = v1 + -1;
          LORelease();
          if (v1 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v5[-3]);
          }
        }
        if (*(unsigned char *)&v5[-1] != 0xff && 0x18 < *(unsigned char *)&v5[-1]) {
          v1 = *(long *)*v5;
          *(long *)*v5 = v1 + -1;
          LORelease();
          if (v1 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v5);
          }
        }
        v5 = &v5[10];
        v6 -= 1;
      } while (v6);
    }
    if (((long *)a1)[0x22])
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(((unsigned long *)a1)[0x23],((long *)a1)[0x22] * 0x50,8);
  }
  v11 = SUB168(v10,0);
  v12 = SUB168(v10,8);
  ((unsigned long *)a1)[0x1d] = v7;
  ((unsigned long *)a1)[0x1e] = v9;
  ((unsigned long *)a1)[0x1f] = v11;
  ((unsigned long *)a1)[0x20] = v12;
  v13 = SUB168(v8,0);
  v14 = SUB168(v8,8);
  ((unsigned long *)a1)[0x21] = v2;
  ((unsigned long *)a1)[0x22] = v13;
  ((unsigned long *)a1)[0x23] = v14;
  ((unsigned long *)a1)[0x24] = v3;
  memcpy(a0,a1,0x130); // tail-call
  return;
}
