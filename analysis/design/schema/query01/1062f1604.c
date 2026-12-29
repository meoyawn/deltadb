// Generated c pseudocode; not original source.
// Address: 0x1062f1604; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RNvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB2_19PersistenceRegistry11deserialize(unsigned short a0,unsigned long a1,unsigned long a2)
{
  unsigned long v1; // d1 | stack - 0xe0
  unsigned long v2; // d0 | stack - 0xd0
  char v3 [24]; // stack - 0x80
  char *v4; // sp | stack - 0x60 | x9
  long v5; // ram 0x1099f7578 | tmp_stxn | x0
  unsigned long v6; // x0 | x21
  unsigned long v7; // stack - 0x68 | x1 | x19
  unsigned long *v8; // x8
  unsigned __int128 v9; // x1:x0
  unsigned long v10; // q1 | stack - 0xd8
  unsigned long v11; // q0 | stack - 0xc8
  char v12 [16]; // pc | q3 | stack - 0xc0 | x8
  char v13 [16]; // q2 | stack - 0xb0
  char v14 [16]; // q0 | stack - 0xa0
  char v15 [16]; // q1 | stack - 0x90
  unsigned long v16; // stack - 0x68 | x1 | x19
  void *v17; // stack - 0x58
  unsigned long *v18; // stack - 0x50 | x9
  void *v19; // stack - 0x48
  
  v6 = a0;
  if (0xfffffffffffffff0 <= dat_1099f7578 || dat_1099f7578 & 8) // branch-flip
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(NODE_TYPES,0,a2,0xffffffff);
  else {
    dat_1099f7578 += 0x10;
  }
  if (dat_1099f7590 <= v6)
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v6,dat_1099f7590,0x10994d530); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  v8 = (unsigned long *)(dat_1099f7588 + v6 * 0x60);
  v1 = *v8;
  v10 = v8[1];
  v2 = v8[2];
  v11 = v8[3];
  *(unsigned __int128 *)v14 = *(char (*)[16])&v8[8];
  *(unsigned __int128 *)v15 = *(char (*)[16])&v8[10];
  *(unsigned __int128 *)v12 = *(char (*)[16])&v8[4];
  *(unsigned __int128 *)v13 = *(char (*)[16])&v8[6];
  v5 = dat_1099f7578 - 0x10;
  LORelease();
  if ((dat_1099f7578 & 0xfffffffffffffff2) != 0x12) { // branch-flip
    dat_1099f7578 = v5;
    v9 = (*(void *)*(unsigned long *)&v12[8])(a1,a2);
    v7 = SUB168(v9,8);
    v5 = SUB168(v9,0);
  }
  else {
    dat_1099f7578 = v5;
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(NODE_TYPES);
    v9 = (*(void *)*(unsigned long *)&v12[8])(a1,a2);
    v7 = SUB168(v9,8);
    v5 = SUB168(v9,0);
  }
  if (v5 != 1)
    return 0;
  v17 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
  v18 = &v2;
  v19 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
  v4 = &v1;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v3,0x109434aad,&v4);
  v4 = (unsigned long *)0xffffffffffffffff;
  v16 = v7;
  __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(v3,&v4);
  return 1;
}
