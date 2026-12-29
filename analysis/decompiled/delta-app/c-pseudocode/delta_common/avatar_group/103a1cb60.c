// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::avatar_group::AvatarGroup>::tooltip::<(&str, usize)>
// Address: 0x103a1cb60; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RINvMs_NtCs5yj3heXl1W2_12delta_common12avatar_groupNtB5_11AvatarGroup7tooltipTRejEEB7_(void *a0,void *a1,unsigned long *a2,unsigned long *a3)
{
  unsigned long v1; // x24
  long v2; // tmp_ldxn | x8
  long *v3; // x8
  unsigned long *v4; // x0 | x22
  unsigned long v5; // x25
  long v6; // x26
  unsigned long v7; // q0 | x23
  
  v7 = *a2;
  v1 = a2[1];
  v5 = a2[2];
  if (((long *)a1)[0x22] != -1) {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsknDSj2gI8Pz_4gpui6window9ElementIdECs5yj3heXl1W2_12delta_common((long)a1 + 0xe8);
    v6 = ((long *)a1)[0x24];
    if (v6) {
      v4 = (unsigned long *)(((long *)a1)[0x23] + 0x40);
      do {
        if (v4[-8] != -2)
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs5yj3heXl1W2_12delta_common12avatar_group15AvatarGroupItemEBF_(&v4[-8]);
        if (0x19 <= *(unsigned char *)&v4[-4]) {
          v3 = (long *)v4[-3];
          v2 = *v3;
          *v3 = v2 + -1;
          LORelease();
          if (v2 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v4[-3]);
          }
        }
        if (*(unsigned char *)&v4[-1] != 0xff && 0x18 < *(unsigned char *)&v4[-1]) {
          v2 = *(long *)*v4;
          *(long *)*v4 = v2 + -1;
          LORelease();
          if (v2 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v4);
          }
        }
        v4 = &v4[10];
        v6 -= 1;
      } while (v6);
    }
    if (((long *)a1)[0x22])
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(((unsigned long *)a1)[0x23],((long *)a1)[0x22] * 0x50,8);
  }
  ((char *)a1)[0xe8] = 5;
  ((unsigned long *)a1)[0x1e] = v5;
  ((char *)a1)[0xf8] = 0x18;
  ((unsigned long *)a1)[0x20] = v7;
  ((unsigned long *)a1)[0x21] = v1;
  v7 = a3[1];
  ((unsigned long *)a1)[0x22] = *a3;
  ((unsigned long *)a1)[0x23] = v7;
  ((unsigned long *)a1)[0x24] = a3[2];
  memcpy(a0,a1,0x130); // tail-call
  return;
}
