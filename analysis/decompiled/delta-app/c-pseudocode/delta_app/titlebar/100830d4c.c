// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::titlebar::TitlebarSegment>::new::<&str>
// Address: 0x100830d4c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RINvMs4_NtCs8hsSsqM5tuH_9delta_app8titlebarNtB6_15TitlebarSegment3newReEB8_(void *a0,unsigned long a1,unsigned long a2)
{
  unsigned long v1; // d0 | stack - 0xae0
  unsigned long v2; // d0 | stack - 0xab8
  char v3 [888]; // stack - 0x560
  unsigned long v4; // d0 | stack - 0x1e8 | stack - 0xab8 | w8
  char v5 [1016]; // stack - 0xa90
  char v6 [304]; // stack - 0x690
  char v7; // stack - 0xad8
  undefined7 v8; // stack - 0xad7
  unsigned long v9; // d1 | stack - 0xad0 | x0
  unsigned long v10; // q1 | stack - 0xac8 | x1
  unsigned long v11; // stack - 0xac0 | x8
  unsigned long v12; // q0 | stack - 0xab0
  unsigned long v13; // d1 | stack - 0xaa8
  unsigned long v14; // q1 | stack - 0xaa0
  unsigned long v15; // stack - 0xa98 | x8
  long v16; // stack - 0x698 | x21
  unsigned long v17; // q0 | stack - 0x1e0 | stack - 0xab0
  unsigned long v18; // d1 | stack - 0x1d8 | stack - 0xaa8
  unsigned long v19; // q1 | stack - 0x1d0 | stack - 0xaa0
  unsigned long v20; // stack - 0x1c8 | stack - 0xa98 | x8
  
  v7 = 0x18;
  v1 = 2;
  v9 = a1;
  v10 = a2;
  __RNvXs3p_NtCsknDSj2gI8Pz_4gpui6windowNtB6_9ElementIdNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v2,&v1);
  __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v3,0x1095062a0);
  if ((char)v4 != '\xff')
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsknDSj2gI8Pz_4gpui6window9ElementIdECs8hsSsqM5tuH_9delta_app(&v4);
  v4 = v2;
  v17 = v12;
  v18 = v13;
  v19 = v14;
  v20 = v15;
  memcpy(a0,v3,0x530);
  ((unsigned short *)a0)[0x298] = 1;
  __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v5,0x109536a38);
  *(unsigned long *)(v16 + 0xf0) = 0x3f80000000000001;
  *(unsigned long *)(v16 + 0xf8) = 0x3f80000000000001;
  *(unsigned long *)(v16 + 0x238) = 2;
  memcpy((void *)((long)a0 + 0x538),v5,0x3f8);
  memcpy((void *)((long)a0 + 0x938),v6,0x130);
  *(unsigned long *)(v16 + 0x1f0) = dat_1073976e0;
  *(unsigned long *)(v16 + 0x1f8) = dat_1073976e8;
  *(unsigned long *)(v16 + 0x120) = 0x3f80000000000000;
  ((unsigned long *)a0)[0x14d] = v1;
  ((unsigned long *)a0)[0x14e] = CONCAT71(v8,v7);
  ((unsigned long *)a0)[0x14f] = v9;
  ((unsigned long *)a0)[0x150] = v10;
  ((unsigned long *)a0)[0x151] = v11;
  ((long *)a0)[0x126] = v16;
  ((unsigned int *)a0)[0x2a4] = 1;
  return;
}
