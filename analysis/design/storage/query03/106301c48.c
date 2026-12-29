// Generated c pseudocode; not original source.
// Address: 0x106301c48; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsb_NtCs3D23YHuNlAj_7deltadb7storageNtB5_27TransactionSqliteConnectionNtNtB5_17sqlite_connection16SqliteConnection8transact(unsigned long *a0,unsigned long a1,unsigned long a2)
{
  unsigned __int128 v1; // x1:x0
  
  if (*(char *)&a0[2] != '\x01') {
    __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb("SQL writes are unavailable in read transactionsErrorextended_code",0x2f); // tail-call
    return;
  }
  v1 = (**(void **)(a0[1] + 0x20))(*a0);
  if (SUB168(v1,0)) {
    (**(void **)(SUB168(v1,8) + 0x50))(SUB168(v1,0),a1,a2); // jump-as-call
    return;
  }
  __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb("SQL access is unavailable for this storage backenda run must contain batchesinvalid run batch byte rangerun batch IDs overlaprun payload timestamp underflowempty run batchrun byte length mismatchNode is already loadedNode must be loaded to serializefailed to write the buffered data",0x32); // tail-call
  return;
}
