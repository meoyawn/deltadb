// Generated c pseudocode; not original source.
// Address: 0x1062f748c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB4_16AppTableRegistry18registered_columns(unsigned long *a0,unsigned long a1,unsigned long a2,unsigned long a3)
{
  unsigned long v1; // ram 0x1099f7598 | ram 0x1099f75b0 | tmp_ldxn | x23 | x8
  void *v2; // x0
  unsigned long *v3; // x8
  unsigned long *v4; // x8
  unsigned long v5; // x20
  void *v6; // x21
  unsigned long v7; // x22
  
  if (0xfffffffffffffff0 <= dat_1099f7598 || dat_1099f7598 & 8) // branch-flip
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(0x1099f7598,0,a3,0xffffffff);
  else {
    dat_1099f7598 += 0x10;
  }
  v1 = dat_1099f75b0;
  v4 = &dat_1099f75a8;
  v5 = dat_1099f75b0 * 0x40;
  if (!(dat_1099f75b0 >> 0x3a) && v5 < 0x7ffffffffffffff9) goto label_1062f7524;
  v7 = 0;
  while( true ) {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v7,v5);
    v4 = v3;
label_1062f7524:
    v6 = (void *)*v4;
    if (!v5) break;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v7 = 8;
    v2 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v5,8);
    if (v2) {
      *a0 = v1;
      a0[1] = (unsigned long)v2;
      a0[2] = 0;
label_1062f75a4:
      if (v1) {
        memcpy(v2,v6,v5);
        a0[2] = v1;
      }
      v1 = dat_1099f7598;
      dat_1099f7598 -= 0x10;
      LORelease();
      if ((v1 & 0xfffffffffffffff2) == 0x12) {
        __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(0x1099f7598); // tail-call
        return;
      }
      return;
    }
  }
  v2 = (void *)0x8;
  *a0 = 0;
  a0[1] = 8;
  a0[2] = 0;
  goto label_1062f75a4;
}
