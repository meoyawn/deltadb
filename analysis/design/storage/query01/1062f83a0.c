// Generated c pseudocode; not original source.
// Address: 0x1062f83a0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RNvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction7reclaim(long *a0,char (*a1)[16])
{
  char v1 [16]; // q0 | stack - 0x70
  int v2 [4]; // stack - 0xb8 | w8
  char v3 [16]; // q0 | stack - 0xa8
  unsigned long v4; // d0 | stack - 0x98
  unsigned long v5; // q0 | stack - 0x90
  unsigned long v6; // d1 | stack - 0x88
  unsigned long v7; // q1 | stack - 0x80
  unsigned long v8; // stack - 0x78 | x8
  char v9 [16]; // q0 | stack - 0x60 | stack - 0xa8
  unsigned long v10; // d0 | stack - 0x50 | stack - 0x98
  unsigned long v11; // q0 | stack - 0x48 | stack - 0x90
  unsigned long v12; // d1 | stack - 0x40 | stack - 0x88
  unsigned long v13; // q1 | stack - 0x38 | stack - 0x80
  unsigned long v14; // stack - 0x30 | stack - 0x78 | x8
  
  *(unsigned __int128 *)v1 = *a1;
  __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuiduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&a0[1],v1);
  (**(void **)(*(long *)(*a0 + 0x38) + 0x210))(v2,*(unsigned long *)(*a0 + 0x30),a1);
  if (v2[0] == -1)
    return 0;
  v10 = v4;
  v11 = v5;
  v12 = v6;
  v13 = v7;
  v14 = v8;
  memcpy(&v9,&v3,0x10);
  return __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(v1);
}
