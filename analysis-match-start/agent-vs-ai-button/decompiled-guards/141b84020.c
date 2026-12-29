// Entry: 141b84020
// Requested addresses: 141b84020
// Status: ok

void FUN_141b84020(undefined8 param_1,longlong param_2)

{
  bool bVar1;
  int aiStackX_10 [4];
  int aiStackX_20 [2];
  
  aiStackX_10[0] = 0;
  FUN_141f59020();
  if (*(longlong *)(param_2 + 0x20) == 0) {
    *(undefined8 *)(param_2 + 0x80) = *(undefined8 *)(*(longlong *)(param_2 + 0x80) + 0x20);
    func_0x000141f7f180(param_2,aiStackX_10);
  }
  else {
    func_0x000141f7f150(param_2,*(undefined8 *)(param_2 + 0x18),aiStackX_10);
  }
  bVar1 = aiStackX_10[0] != 0;
  aiStackX_20[0] = 0;
  FUN_141f59020();
  if (*(longlong *)(param_2 + 0x20) == 0) {
    *(undefined8 *)(param_2 + 0x80) = *(undefined8 *)(*(longlong *)(param_2 + 0x80) + 0x20);
    func_0x000141f7f180(param_2,aiStackX_20);
  }
  else {
    func_0x000141f7f150(param_2,*(undefined8 *)(param_2 + 0x18),aiStackX_20);
  }
  *(ulonglong *)(param_2 + 0x20) =
       (ulonglong)(*(longlong *)(param_2 + 0x20) != 0) + *(longlong *)(param_2 + 0x20);
  FUN_141a3b130(param_1,bVar1,aiStackX_20[0] != 0);
  return;
}


