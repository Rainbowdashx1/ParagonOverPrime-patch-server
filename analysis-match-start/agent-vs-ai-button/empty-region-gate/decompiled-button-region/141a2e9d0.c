// Entry: 141a2e9d0
// Requested addresses: 141a2e9d0
// Status: ok

void FUN_141a2e9d0(longlong param_1)

{
  undefined8 uVar1;
  longlong lVar2;
  undefined8 uStack_28;
  int iStack_20;
  undefined4 uStack_1c;
  
  uStack_28 = 0;
  iStack_20 = *(int *)(param_1 + 0x3a0);
  lVar2 = (longlong)iStack_20;
  uVar1 = *(undefined8 *)(param_1 + 0x398);
  if (iStack_20 == 0) {
    uStack_1c = 0;
  }
  else {
    FUN_1408132f0(&uStack_28,iStack_20,0);
    func_0x0001443f7454(uStack_28,uVar1,lVar2 * 2);
  }
  uVar1 = func_0x000141736e80(param_1);
  FUN_141749620(uVar1,0,&uStack_28);
  uStack_28 = 0;
  iStack_20 = *(int *)(param_1 + 0x3a0);
  lVar2 = (longlong)iStack_20;
  uVar1 = *(undefined8 *)(param_1 + 0x398);
  if (iStack_20 == 0) {
    uStack_1c = 0;
  }
  else {
    FUN_1408132f0(&uStack_28,iStack_20,0);
    func_0x0001443f7454(uStack_28,uVar1,lVar2 * 2);
  }
  uVar1 = FUN_1414e04a0(param_1);
  FUN_141500b00(uVar1,&uStack_28);
  uStack_28 = 0;
  iStack_20 = *(int *)(param_1 + 0x3a0);
  lVar2 = (longlong)iStack_20;
  uVar1 = *(undefined8 *)(param_1 + 0x398);
  if (iStack_20 == 0) {
    uStack_1c = 0;
  }
  else {
    FUN_1408132f0(&uStack_28,iStack_20,0);
    func_0x0001443f7454(uStack_28,uVar1,lVar2 * 2);
  }
  uVar1 = func_0x00014153d070(param_1);
  FUN_1415558e0(uVar1,&uStack_28);
  return;
}


