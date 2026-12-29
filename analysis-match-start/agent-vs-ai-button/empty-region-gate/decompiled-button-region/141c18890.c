// Entry: 141c18890
// Requested addresses: 141c18890
// Status: ok

void FUN_141c18890(undefined8 param_1,longlong param_2)

{
  longlong lVar1;
  longlong lVar2;
  longlong lStack_28;
  ulonglong uStack_20;
  undefined8 uStack_18;
  int iStack_10;
  undefined4 uStack_c;
  
  lStack_28 = 0;
  uStack_20 = 0;
  FUN_141f5a0a0();
  if (*(longlong *)(param_2 + 0x20) == 0) {
    *(undefined8 *)(param_2 + 0x80) = *(undefined8 *)(*(longlong *)(param_2 + 0x80) + 0x20);
    func_0x000141f7f180(param_2,&lStack_28);
  }
  else {
    func_0x000141f7f150(param_2,*(undefined8 *)(param_2 + 0x18),&lStack_28);
  }
  lVar1 = lStack_28;
  *(ulonglong *)(param_2 + 0x20) =
       (ulonglong)(*(longlong *)(param_2 + 0x20) != 0) + *(longlong *)(param_2 + 0x20);
  uStack_18 = 0;
  lVar2 = (longlong)(int)uStack_20;
  iStack_10 = (int)uStack_20;
  if ((int)uStack_20 == 0) {
    uStack_c = 0;
  }
  else {
    FUN_1408132f0(&uStack_18,uStack_20 & 0xffffffff,0);
    func_0x0001443f7454(uStack_18,lVar1,lVar2 * 2);
  }
  FUN_1415558e0(param_1,&uStack_18);
  if (lStack_28 != 0) {
    FUN_141ca4720();
  }
  return;
}


