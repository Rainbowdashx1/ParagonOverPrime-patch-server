// Entry: 141b4efd0
// Requested addresses: 141b4efd0
// Status: ok

void FUN_141b4efd0(undefined8 param_1,longlong param_2)

{
  longlong lVar1;
  longlong lVar2;
  undefined4 auStackX_10 [2];
  undefined4 auStackX_20 [2];
  undefined8 *puVar3;
  longlong lStack_40;
  ulonglong uStack_38;
  undefined8 uStack_30;
  int iStack_28;
  undefined4 uStack_24;
  
  auStackX_20[0] = 0;
  FUN_141f59650();
  if (*(longlong *)(param_2 + 0x20) == 0) {
    *(undefined8 *)(param_2 + 0x80) = *(undefined8 *)(*(longlong *)(param_2 + 0x80) + 0x20);
    func_0x000141f7f180(param_2,auStackX_20);
  }
  else {
    func_0x000141f7f150(param_2,*(undefined8 *)(param_2 + 0x18),auStackX_20);
  }
  lStack_40 = 0;
  uStack_38 = 0;
  FUN_141f5a0a0();
  if (*(longlong *)(param_2 + 0x20) == 0) {
    *(undefined8 *)(param_2 + 0x80) = *(undefined8 *)(*(longlong *)(param_2 + 0x80) + 0x20);
    func_0x000141f7f180(param_2,&lStack_40);
  }
  else {
    func_0x000141f7f150(param_2,*(undefined8 *)(param_2 + 0x18),&lStack_40);
  }
  auStackX_10[0] = 0;
  FUN_141f59650();
  if (*(longlong *)(param_2 + 0x20) == 0) {
    *(undefined8 *)(param_2 + 0x80) = *(undefined8 *)(*(longlong *)(param_2 + 0x80) + 0x20);
    func_0x000141f7f180(param_2,auStackX_10);
  }
  else {
    func_0x000141f7f150(param_2,*(undefined8 *)(param_2 + 0x18),auStackX_10);
  }
  lVar1 = lStack_40;
  *(ulonglong *)(param_2 + 0x20) =
       (ulonglong)(*(longlong *)(param_2 + 0x20) != 0) + *(longlong *)(param_2 + 0x20);
  puVar3 = &uStack_30;
  uStack_30 = 0;
  lVar2 = (longlong)(int)uStack_38;
  iStack_28 = (int)uStack_38;
  if ((int)uStack_38 == 0) {
    uStack_24 = 0;
  }
  else {
    FUN_1408132f0(&uStack_30,uStack_38 & 0xffffffff,0);
    func_0x0001443f7454(uStack_30,lVar1,lVar2 * 2);
  }
  FUN_1415af8b0(param_1,auStackX_20[0],&uStack_30,auStackX_10[0],puVar3);
  if (lStack_40 != 0) {
    FUN_141ca4720();
  }
  return;
}


