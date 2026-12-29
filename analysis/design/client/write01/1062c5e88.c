// Generated c pseudocode; not original source.
// Address: 0x1062c5e88; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvMs4_NtCs3D23YHuNlAj_7deltadb7storageNtB6_20TransactionalStorage13enqueue_writeTTINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtNtB8_6client9timelines15HistoryTimelineEbEIB1l_NtNtB8_7history9HistoryIdEIB1l_NtB6_32HistoryCheckpointBoundaryInstallEENCINvMsY_B1V_NtB1V_6Client5writeB1j_NCNCNvB3V_11save_deltas0s_0E0EB8_(char (*a0)[16],void *a1,unsigned long a2,unsigned long a3,char (*a4)[16],unsigned long a5,unsigned long a6) // return-dupe x2
{
  char v1; // tmp_ldwn | w8
  unsigned char v2; // w28
  char (*v3)[16]; // stack - 0x78 | x0 | x19 | x8
  long *v4; // stack - 0x68 | stack - 0x80 | x1 | x8
  bool v5; // tmpzr | w27 | zr
  long v6; // tmp_ldxn | x8
  char (*v7)[16]; // stack - 0x78 | x0 | x19
  long *v8; // stack - 0x68 | stack - 0x80 | x1
  char v9; // wzr
  char v10 [16]; // d0 | q0 | q1 | x1:x0
  unsigned long v11; // q0 | x0
  unsigned long v12; // d1
  unsigned long v13; // q1
  char v14 [12]; // w1:x0
  long v15; // stack - 0x70 | x0
  
  v2 = ((unsigned char *)a1)[0x70];
  v14 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v7 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x90,8);
  if (v7) { // branch-flip
    *(unsigned long *)&v10[8] = 1;
    *(unsigned long *)v10 = 1;
    *v7 = *(unsigned __int128 *)v10;
    *(unsigned int *)&v7[4][8] = 0xfffffffe;
    v7[5][0] = 0;
    *(unsigned long *)&v7[5][8] = 0;
    v7[6][8] = 0;
    *(unsigned long *)v7[7] = 0;
    v7[8][0] = 0;
    v7[8][8] = 0;
    v6 = *(long *)*v7;
    *(long *)*v7 = v6 + 1;
    if (0 <= v6) {
      v3 = v7;
      if (!(v2 & 1)) {
        *(unsigned __int128 *)v10 = __RNvMs_Cs2o84c17iHwJ_13async_channelINtB4_6SenderINtNtCs5IxHEF41lnq_15futures_channel7oneshot8ReceiverNtNtCs3D23YHuNlAj_7deltadb7storage17QueuedStorageWorkEE8try_sendB1F_(a2,v7);
        v8 = SUB168(*(unsigned __int128 *)v10,8);
        v15 = SUB168(*(unsigned __int128 *)v10,0);
        v5 = v15 == 2;
        if (!v5) {
          *(char *)&v8[0x11] = 1;
          LOAcquire();
          v1 = *(char *)&v8[0xd];
          *(char *)&v8[0xd] = '\x01';
          LORelease();
          v4 = v8;
          if (!v1) {
            v6 = v8[0xb];
            v8[0xb] = 0;
            *(char *)&v8[0xd] = v9;
            if (v6)
              (**(void **)(v6 + 0x18))(v8[0xc]);
          }
          LOAcquire();
          v1 = *(char *)&v8[0x10];
          *(char *)&v8[0x10] = '\x01';
          LORelease();
          if (!v1) {
            v6 = v8[0xe];
            v8[0xe] = 0;
            *(char *)&v8[0x10] = v9;
            if (v6)
              (**(void **)(v6 + 8))(v8[0xf]);
          }
          v6 = *v4;
          *v4 = v6 + -1;
          LORelease();
          if (v6 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerNtNtCs3D23YHuNlAj_7deltadb7storage17QueuedStorageWorkEE9drop_slowB1y_(&v4);
          }
        }
        a0[9][8] = 0;
        a0[9][9] = v5;
        v11 = *(unsigned long *)&a4[2][8];
        v12 = *(unsigned long *)a4[3];
        v13 = *(unsigned long *)&a4[3][8];
        *(unsigned long *)a0[2] = *(unsigned long *)a4[2];
        *(unsigned long *)&a0[2][8] = v11;
        *(unsigned long *)a0[3] = v12;
        *(unsigned long *)&a0[3][8] = v13;
        v11 = *(unsigned long *)&a4[4][8];
        v12 = *(unsigned long *)a4[5];
        v13 = *(unsigned long *)&a4[5][8];
        *(unsigned long *)a0[4] = *(unsigned long *)a4[4];
        *(unsigned long *)&a0[4][8] = v11;
        *(unsigned long *)a0[5] = v12;
        *(unsigned long *)&a0[5][8] = v13;
        v11 = ((unsigned long *)*a4)[1];
        v12 = *(unsigned long *)a4[1];
        v13 = *(unsigned long *)&a4[1][8];
        *(unsigned long *)*a0 = *(unsigned long *)*a4;
        ((unsigned long *)*a0)[1] = v11;
        *(unsigned long *)a0[1] = v12;
        *(unsigned long *)&a0[1][8] = v13;
        *(unsigned long *)a0[8] = a5;
        *(unsigned long *)&a0[8][8] = a6;
        *(long *)a0[6] = SUB128(v14,0);
        *(int *)&a0[6][8] = SUB124(v14,8);
        *(unsigned long *)a0[7] = a3;
        *(char (**)[16])&a0[7][8] = v7;
        a0[9][10] = 0;
        return;
      }
      *(unsigned short *)&a0[9][8] = 1;
      v11 = *(unsigned long *)&a4[2][8];
      v12 = *(unsigned long *)a4[3];
      v13 = *(unsigned long *)&a4[3][8];
      *(unsigned long *)a0[2] = *(unsigned long *)a4[2];
      *(unsigned long *)&a0[2][8] = v11;
      *(unsigned long *)a0[3] = v12;
      *(unsigned long *)&a0[3][8] = v13;
      v11 = *(unsigned long *)&a4[4][8];
      v12 = *(unsigned long *)a4[5];
      v13 = *(unsigned long *)&a4[5][8];
      *(unsigned long *)a0[4] = *(unsigned long *)a4[4];
      *(unsigned long *)&a0[4][8] = v11;
      *(unsigned long *)a0[5] = v12;
      *(unsigned long *)&a0[5][8] = v13;
      *(unsigned __int128 *)v10 = a4[1];
      *a0 = *a4;
      a0[1] = *(unsigned __int128 *)v10;
      *(unsigned long *)a0[8] = a5;
      *(unsigned long *)&a0[8][8] = a6;
      *(long *)a0[6] = SUB128(v14,0);
      *(int *)&a0[6][8] = SUB124(v14,8);
      *(unsigned long *)a0[7] = a3;
      *(char (**)[16])&a0[7][8] = v7;
      a0[9][10] = 0;
      v7[8][8] = 1;
      LOAcquire();
      v1 = v7[6][8];
      v7[6][8] = '\x01';
      LORelease();
      if (!v1) {
        v6 = *(long *)&v7[5][8];
        v11 = *(unsigned long *)v7[6];
        *(unsigned long *)&v7[5][8] = 0;
        v7[6][8] = v9;
        if (v6)
          (**(void **)(v6 + 0x18))(v11);
      }
      LOAcquire();
      v1 = v7[8][0];
      v7[8][0] = 1;
      LORelease();
      if (!v1) {
        v6 = *(long *)v7[7];
        v11 = *(unsigned long *)&v7[7][8];
        *(unsigned long *)v7[7] = 0;
        v7[8][0] = v9;
        if (v6)
          (**(void **)(v6 + 8))(v11);
      }
      v6 = *(long *)*v3;
      *(long *)*v3 = v6 + -1;
      LORelease();
      if (v6 != 1)
        return;
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerNtNtCs3D23YHuNlAj_7deltadb7storage17QueuedStorageWorkEE9drop_slowB1y_(&v3);
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x90);
  }
  (*(void *)SoftwareBreakpoint(1,0x1062c60c4))(); // jump-as-call
  return;
}
