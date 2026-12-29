// Generated c pseudocode; not original source.
// Address: 0x106110818; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client28wake_requires_reload_waiters(unsigned long a0,unsigned long a1)
{
  long *v1; // stack - 0x48 | x0 | x21
  long v2; // tmp_ldxn | x8
  long *v3; // x0 | x21
  unsigned long v4; // stack - 0x40
  unsigned long v5; // stack - 0x38
  
  v3 = (long *)__RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client21existing_history_sync();
  if (v3) {
    v1 = v3;
    __RNvMs1d_NtCs3D23YHuNlAj_7deltadb6clientNtB6_19HistorySyncChannels12request_sync(&v3[2]);
    v2 = *v3;
    *v3 = v2 + -1;
    LORelease();
    if (v2 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client19HistorySyncChannelsE9drop_slowBK_(&v1);
    }
  }
  v1 = NULL;
  v4 = 8;
  v5 = 0;
  __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client30notify_history_remote_advanced(a0,a1,&v1);
  return;
}
