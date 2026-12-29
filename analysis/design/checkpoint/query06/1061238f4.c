// Generated c pseudocode; not original source.
// Address: 0x1061238f4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvNtCs3D23YHuNlAj_7deltadb6client26enqueue_checkpoint_packing(long *a0,char (*a1)[16],unsigned long a2)
{
  long v1; // x9
  char v2; // tmp_ldwn | w8
  bool v3; // tmp
  unsigned long v4; // x8
  unsigned char v5; // w19
  char v6 [16]; // q0 | stack - 0x1138 | stack - 0x1140 | stack - 0x1168 | x0 | x9
  long *v7; // stack - 0x1168 | x8
  long *v8; // stack - 0x1160 | x8
  long v9 [265]; // stack - 0x19b8 | x0 | x21
  char v10 [224]; // stack - 0x1120
  char v11 [16]; // stack - 0x1150
  long v12; // tmp_ldxn | x11 | x8
  char *v13; // x0
  unsigned long v14; // x1
  unsigned long v15; // x1
  long *v16; // x1 | x8
  long v17; // x1 | x11 | x19 | x23 | x8
  unsigned long v18; // x1
  unsigned long v19; // x1
  unsigned long v20; // x1
  unsigned long v21; // x1
  unsigned long v22; // x8
  unsigned long v23; // x9
  long v24; // stack - 0x19b8 | tmp_ldxn | x0 | x21 | x8
  char v25; // wzr
  unsigned __int128 v26; // x1:x0
  char v27; // stack - 0x1170
  unsigned long v28; // stack - 0x1158 | x8
  unsigned long v29; // stack - 0x1130 | stack - 0x1158 | x8
  unsigned long v30; // stack - 0x1128 | x0 | x19
  unsigned long v31; // stack - 0x1040
  char v32; // stack - 0x50
  
  v31 = 0;
  v24 = *a0;
  if (((!(*(unsigned char *)(v24 + 0x5d8) & 1)) && (*(long *)(v24 + 0x568))) && (!*(char *)(v24 + 0x6e0))) {
    if (*(char *)(v24 + 0x220)) // branch-flip
      __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v24 + 0x220,a1,0xffffffff);
    else {
      *(char *)(v24 + 0x220) = '\x01';
    }
    if (a2 & 1) {
      *(unsigned __int128 *)v6 = *a1;
      if (__RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuiduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(v24 + 0x248,v6)) {
        v13 = (char *)(v24 + 0x220);
        if (*v13 == '\x01') {
          *v13 = v25;
          return;
        }
        __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v13,0); // return-dupe
        return;
      }
    }
    *(unsigned __int128 *)v6 = *a1;
    v26 = __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuiduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(v24 + 0x268,v6);
    v20 = SUB168(v26,8);
    if (!(SUB168(v26,0) & 1)) {
      v23 = *(unsigned long *)(v24 + 0x240);
      v22 = *(unsigned long *)(v24 + 0x228);
      if (v23 == v22) {
        __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdE4growB19_(v24 + 0x228);
        v23 = *(unsigned long *)(v24 + 0x240);
        v22 = *(unsigned long *)(v24 + 0x228);
        v20 = v14;
      }
      *(unsigned long *)(v24 + 0x240) = v23 + 1;
      v23 = *(long *)(v24 + 0x238) + v23;
      v4 = 0;
      if (v22 <= v23)
        v4 = v22;
      *(char (*)[16])(*(long *)(v24 + 0x230) + (v23 - v4) * 0x10) = *a1;
    }
    v5 = *(unsigned char *)(v24 + 0x288);
    *(char *)(v24 + 0x288) = 1;
    if (*(char *)(v24 + 0x220) != '\x01') { // branch-flip
      __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v24 + 0x220,0);
      v20 = v15;
    }
    else {
      *(char *)(v24 + 0x220) = v25;
    }
    if (!(v5 & 1)) {
      while( true ) {
        v17 = *(long *)(v24 + 8);
label_106123a70:
        if (v17 != -1) {
          if (0 <= v17) goto label_106123a7c;
          *(unsigned long *)&v6[8] = (unsigned long)__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
          *(unsigned long *)v6 = (long *)s_1099426f0;
          __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x109437e81,v6,0x109942700);
          v20 = v19;
          goto label_106123bf8;
        }
        InstructionSynchronizationBarrier();
      }
    }
  }
  return;
label_106123a7c:
  v1 = v17 + 1;
  v12 = *(long *)(v24 + 8);
  v3 = v12 == v17;
  v17 = v12;
  if (v3) {
    *(long *)(v24 + 8) = v1;
    v27 = 0;
    v9[0] = v24; // branch-flip
    if (*(char *)(v24 + 400)) {
label_106123bf8:
      __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v24 + 400,v20,0xffffffff);
    }
    else {
      *(char *)(v24 + 400) = '\x01';
    }
    *(long *)v6 = (long *)(*(long *)(v24 + 0x198) + 0x10);
    v26 = __RINvMs1_NtNtCs1l1avPAxHTj_8arc_swap4debt4listNtB6_9LocalNode4withINtNtNtBa_8strategy6hybrid16HybridProtectionINtNtCshxvaOLs88l5_5alloc4sync3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersioneduEEENCNvXs3_B14_INtB14_14HybridStrategyNtB14_13DefaultConfigEINtNtB16_6sealed13InnerStrategyB1J_E4load0ECs3D23YHuNlAj_7deltadb(v6);
    v16 = SUB168(v26,8);
    *(long **)v6 = SUB168(v26,0);
    v17 = (*(long **)v6)[2];
    *(unsigned long *)&v6[8] = 0;
    if ((v16) && ((long *)*v16 == &(*(long **)v6)[2]))
      *v16 = 3;
    else {
      v12 = **(long **)v6;
      **(long **)v6 = v12 + -1;
      LORelease();
      if (v12 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersioneduEE9drop_slowCs3D23YHuNlAj_7deltadb(v6,v17);
      }
    }
    __RNvMNtCs5msrwDcjMdD_5watch8snapshotINtB2_5StateNtNtCs3D23YHuNlAj_7deltadb18remote_sync_signal9SyncRoundE9subscribeBN_(&v7,v24 + 0x198,v17);
    if (*(char *)(v24 + 400) != '\x01') { // branch-flip
      __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v24 + 400,0);
      v2 = *(char *)(v24 + 0x90);
      v20 = v21;
      if (!v2)
        *(char *)(v24 + 0x90) = '\x01';
    }
    else {
      *(char *)(v24 + 400) = v25;
      v2 = *(char *)(v24 + 0x90);
      v20 = v18;
      if (!v2)
        *(char *)(v24 + 0x90) = '\x01';
    }
    if (v2) { // branch-flip
      __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v24 + 0x90,v20,0xffffffff);
      v2 = *(char *)(v24 + 0x6e0);
    }
    else {
      v2 = *(char *)(v24 + 0x6e0);
    }
    if (v2) {
      v13 = (char *)(v24 + 0x90);
      if (*v13 != '\x01') // branch-flip
        __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v13,0);
      else {
        *v13 = v25;
      }
      __RNvXs2_NtCs5msrwDcjMdD_5watch8snapshotINtB5_8ReceiveruENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(&v7);
      v24 = *v7;
      *v7 = v24 + -1;
      LORelease();
      if (v24 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot5StateuEE9drop_slowCs3D23YHuNlAj_7deltadb(&v7);
      }
      v24 = *v8;
      *v8 = v24 + -1;
      LORelease();
      if (v24 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_waker11AtomicWakerE9drop_slowCs3D23YHuNlAj_7deltadb(&v8);
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNCNvNtCs3D23YHuNlAj_7deltadb6client26enqueue_checkpoint_packing0EBH_(v9);
      return;
    }
    v26 = __RINvNtCs5IxHEF41lnq_15futures_channel7oneshot7channeluECs3D23YHuNlAj_7deltadb();
    v17 = *(long *)(v24 + 0xa8);
    if (v17 == *(long *)(v24 + 0x98))
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc4WeakINtNtCs8Mbv00yxnRz_4core4cell7RefCellINtNtCs3D23YHuNlAj_7deltadb5patch5PatchjEEEE8grow_oneB1I_((long *)(v24 + 0x98));
    *(long *)(*(long *)(v24 + 0xa0) + v17 * 8) = SUB168(v26,8);
    *(long *)(v24 + 0xa8) = v17 + 1;
    memcpy(v10,v9,0x850);
    *(unsigned long *)&v6[8] = (unsigned long)v8;
    *(unsigned long *)v6 = v7;
    v29 = v28;
    v32 = 0;
    v30 = SUB168(v26,0);
    __RINvMs_NtCshe69um9x0vu_9scheduler8executorNtB5_18BackgroundExecutor19spawn_with_priorityNCINvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB1x_6Client28spawn_closeable_history_taskNCNvB1x_26enqueue_checkpoint_packing0E0EB1z_(v11,v24 + 0x2e0,2,v6,0x109944230);
    __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCs3D23YHuNlAj_7deltadb(v11);
    v13 = (char *)(v24 + 0x90);
    if (*v13 == '\x01') {
      *v13 = v25;
      return;
    }
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v13,0);
    return;
  }
  goto label_106123a70;
}
