// Generated c pseudocode; not original source.
// Address: 0x1062fb3fc; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
char * __RNvMsl_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_12StorageState18insert_node_handle(long a0,unsigned long a1,long a2,unsigned int a3,unsigned int a4,unsigned short a5)
{
  long v1; // x9
  bool v2; // tmp
  char *v3; // stack - 0x60 | x0 | x23
  long v4; // tmp_ldxn | x11 | x8
  unsigned long v5; // ram 0x1099f7578 | ram 0x1099f7590 | tmp_stxn | x1
  unsigned long v6; // x0 | x8
  char *v7; // stack - 0x60 | x0 | x23
  long v8; // x0 | x11 | x8
  unsigned long v9; // x26
  unsigned __int128 v10; // x1:x0
  void *v11; // stack - 0x58
  
  if (0xfffffffffffffff0 <= dat_1099f7578 || dat_1099f7578 & 8) // branch-flip
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(NODE_TYPES,0,a2,0xffffffff);
  else {
    dat_1099f7578 += 0x10;
  }
  v6 = a5;
  v5 = dat_1099f7590;
  if (v6 < dat_1099f7590) {
    v9 = *(unsigned long *)(dat_1099f7588 + v6 * 0x60 + 0x50);
    v5 = dat_1099f7578 - 0x10;
    LORelease();
    v6 = dat_1099f7578 & 0xfffffffffffffff2;
    dat_1099f7578 = v5;
    if (v6 == 0x12) goto label_1062fb5cc;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v7 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x50,8);
    if (v7) {
      while( true ) {
        v7[0] = '\x01';
        v7[1] = '\0';
        v7[2] = '\0';
        v7[3] = '\0';
        v7[4] = '\0';
        v7[5] = '\0';
        v7[6] = '\0';
        v7[7] = '\0';
        v7[8] = '\x01';
        v7[9] = '\0';
        v7[10] = '\0';
        v7[0xb] = '\0';
        v7[0xc] = '\0';
        v7[0xd] = '\0';
        v7[0xe] = '\0';
        v7[0xf] = '\0';
        v7[0x10] = '\0';
        v7[0x11] = '\0';
        v7[0x12] = '\0';
        v7[0x13] = '\0';
        v7[0x14] = '\0';
        v7[0x15] = '\0';
        v7[0x16] = '\0';
        v7[0x17] = '\0';
        *(unsigned int *)&v7[0x18] = a3;
        *(unsigned int *)&v7[0x1c] = a4;
        *(unsigned long *)&v7[0x20] = a1;
        *(long *)&v7[0x28] = a2;
        v7[0x38] = '\0';
        v7[0x39] = '\0';
        v7[0x3a] = '\0';
        v7[0x3b] = '\0';
        v7[0x3c] = '\0';
        v7[0x3d] = '\0';
        v7[0x3e] = '\0';
        v7[0x3f] = '\0';
        v7[0x40] = '\0';
        v7[0x41] = '\0';
        v7[0x42] = '\0';
        v7[0x43] = '\0';
        v7[0x44] = '\0';
        v7[0x45] = '\0';
        v7[0x46] = '\0';
        v7[0x47] = '\0';
        *(unsigned long *)&v7[0x30] = v9;
        *(unsigned short *)&v7[0x48] = a5;
        v7[0x4a] = '\0';
        v7[0x4b] = '\0';
label_1062fb500:
        v8 = *(long *)&v7[8];
label_1062fb504:
        if (v8 == -1) goto label_1062fb4fc;
        if (0 <= v8) goto label_1062fb510;
        v3 = s_1099426f0;
        v11 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x109437e81,&v3,0x109942700);
label_1062fb5cc:
        __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(NODE_TYPES);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v7 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x50,8);
        if (!v7) break;
      }
    }
    v10 = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x50);
    v5 = SUB168(v10,8);
    v6 = SUB168(v10,0);
  }
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v6,v5,0x10994d548); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
label_1062fb4fc:
  InstructionSynchronizationBarrier();
  goto label_1062fb500;
label_1062fb510:
  v1 = v8 + 1;
  v4 = *(long *)&v7[8];
  v2 = v4 == v8;
  v8 = v4;
  if (v2) {
    *(long *)&v7[8] = v1;
    v8 = __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtNtCs3D23YHuNlAj_7deltadb7storage5state6NodeIdNtBP_14WeakNodeHandleINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBT_(a0 + 0x30,a1,v7);
    if ((unsigned long)(v8 - 1U) <= 0xfffffffffffffffd) {
      v4 = *(long *)(v8 + 8);
      *(long *)(v8 + 8) = v4 + -1;
      LORelease();
      if (v4 == 1) {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,0x50,8);
      }
    }
    if (a2) {
      v3 = v7;
      __RNvMsl_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_12StorageState12clock_insert(a0,&v3);
    }
    return v7;
  }
  goto label_1062fb504;
}
