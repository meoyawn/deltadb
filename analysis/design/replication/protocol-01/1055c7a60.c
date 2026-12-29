// Generated c pseudocode; not original source.
// Address: 0x1055c7a60; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsd_NtCselsIFnXOfRf_12delta_remote6remoteNtB5_16InFlightRequests6insert(unsigned long a0,unsigned int a1,unsigned long a2,unsigned long a3,void *a4,unsigned long a5,unsigned long a6,unsigned int a7,char a8) // return-dupe x3
{
  long *v1; // x9
  char v2; // tmp_ldwn | w8
  char v3; // stack + 0x0 | w25
  long *v4; // stack - 0x1f0 | x20
  char v5 [304]; // stack - 0x1c0
  char v6 [8]; // stack - 0x350
  unsigned long v7; // stack - 0x1e0 | x0 | x27
  char v8 [320]; // stack - 0x330
  long *v9 [2]; // stack - 0x1f0 | x20 | x8
  long v10; // tmp_ldxn | x8
  char v11 [12]; // w1:x0
  int v12; // stack - 0x348 | w8
  unsigned int v13; // stack - 0x1d8 | w1 | w28
  unsigned long v14; // stack - 0x1d0 | x20 | x6
  unsigned int v15; // stack - 0x1c8 | w19 | w7
  unsigned long v16; // stack - 0x90 | x2 | x24
  unsigned long v17; // stack - 0x88 | x23 | x3
  unsigned long v18; // stack - 0x80 | x21 | x5
  char v19; // stack + 0x0 | stack - 0x78 | w25
  
  v3 = a8;
  v11 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
  v16 = a2;
  v17 = a3;
  memcpy(v5,a4,0x130);
  v19 = v3;
  v7 = SUB128(v11,0);
  v13 = SUB124(v11,8);
  v14 = a6;
  v15 = a7;
  v18 = a5;
  __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapmNtNtCselsIFnXOfRf_12delta_remote6remote15InFlightRequestINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBS_(v6,a0,a1,&v7);
  if (v12 == -1)
    return;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCshvfOvuTnwyl_21delta_remote_protocol11RequestBodyECselsIFnXOfRf_12delta_remote(v8);
  v4 = v9[0];
  *(unsigned int *)&v9[0][0x26] = 1;
  v1 = &v9[0][0x22];
  LOAcquire();
  v2 = *(char *)v1;
  *(char *)v1 = '\x01';
  LORelease();
  if (!v2) {
    v10 = v9[0][0x20];
    v9[0][0x20] = 0;
    *(unsigned int *)v1 = 0;
    if (v10)
      (**(void **)(v10 + 8))(v9[0][0x21]);
  }
  LOAcquire();
  v2 = *(char *)&v4[0x25];
  *(char *)&v4[0x25] = '\x01';
  LORelease();
  if (v2) { // branch-flip
    v10 = *v9[0];
    *v9[0] = v10 + -1;
    LORelease();
    if (v10 != 1)
      return;
  }
  else {
    v10 = v4[0x23];
    v4[0x23] = 0;
    if (v10)
      (**(void **)(v10 + 0x18))(v4[0x24]);
    *(unsigned int *)&v4[0x25] = 0;
    v10 = *v9[0];
    *v9[0] = v10 + -1;
    LORelease();
    if (v10 != 1)
      return;
  }
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerINtNtCs8Mbv00yxnRz_4core6result6ResultNtCshvfOvuTnwyl_21delta_remote_protocol12ResponseBodyNtNtCselsIFnXOfRf_12delta_remote6remote11RemoteErrorEEE9drop_slowB31_(v9);
  return;
}
