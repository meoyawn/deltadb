// Generated c pseudocode; not original source.
// Address: 0x1062f93a4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RNvMsh_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction13complete_read(long *a0)
{
  long v1; // x8
  
  v1 = *a0;
  if (0x7fffffffffffffff <= *(unsigned long *)(v1 + 0x40)) { // branch-flip
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994e3d8);
label_1062f9408:
    __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt("read transaction dirtied durable nodesdirty node must have a fetched refcountassertion failed: handle.db_rc == Some(0)assertion failed: matches!(handle.db_rc, Some(0) | None)",0x4d,0x10994e450);
label_1062f9420:
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994e3f0);
label_1062f942c:
    __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt("read transaction dirtied durable rootsread transaction dirtied durable nodesdirty node must have a fetched refcountassertion failed: handle.db_rc == Some(0)assertion failed: matches!(handle.db_rc, Some(0) | None)",0x4d,0x10994e438);
  }
  else {
    if (*(long *)(v1 + 0x60)) goto label_1062f9408;
    if (0x7fffffffffffffff <= *(unsigned long *)(v1 + 0x68)) goto label_1062f9420;
    if (*(long *)(v1 + 0x88)) goto label_1062f942c;
    if (*(unsigned long *)(v1 + 0x90) <= 0x7ffffffffffffffe) {
      if (!*(long *)(v1 + 0xb0))
        return 0;
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt("read transaction deleted durable rootsread transaction dirtied durable rootsread transaction dirtied durable nodesdirty node must have a fetched refcountassertion failed: handle.db_rc == Some(0)assertion failed: matches!(handle.db_rc, Some(0) | None)",0x4d,0x10994e420); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994e408);
  __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt("read transaction deleted durable rootsread transaction dirtied durable rootsread transaction dirtied durable nodesdirty node must have a fetched refcountassertion failed: handle.db_rc == Some(0)assertion failed: matches!(handle.db_rc, Some(0) | None)",0x4d,0x10994e420);
}
