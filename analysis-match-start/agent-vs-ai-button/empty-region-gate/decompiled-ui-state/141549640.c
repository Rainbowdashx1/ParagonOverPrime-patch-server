// Entry: 141549640
// Requested addresses: 141549640
// Status: ok

void FUN_141549640(longlong param_1,undefined8 param_2,undefined8 param_3,undefined8 param_4)

{
  longlong *plVar1;
  char cVar2;
  longlong lVar3;
  int iVar4;
  undefined *puVar5;
  undefined4 uVar6;
  
  if (*(char *)(param_1 + 0x14a) == '\0') {
    return;
  }
  *(undefined1 *)(param_1 + 0x14a) = 0;
  if (*(char *)(param_1 + 0x149) == '\0') {
    iVar4 = *(int *)(param_1 + 0x130) + 1;
    uVar6 = *(undefined4 *)(param_1 + 300);
  }
  else {
    *(undefined1 *)(param_1 + 0x149) = 0;
    lVar3 = FUN_14153d080();
    if (lVar3 == 0) {
      return;
    }
    FUN_1415569e0(lVar3,*(undefined4 *)(param_1 + 0xe0),*(undefined4 *)(param_1 + 0xe4));
    if ((*(int *)(param_1 + 0xe0) == 1) || (*(int *)(param_1 + 0x128) <= *(int *)(param_1 + 0xe4)))
    {
      if (*(int *)(param_1 + 0x158) < 1) {
        return;
      }
      puVar5 = &UNK_144592800;
      plVar1 = (longlong *)(param_1 + 0x150);
      uVar6 = *(undefined4 *)(*plVar1 + 8);
      cVar2 = FUN_14153e550(param_1);
      if (cVar2 != '\0') {
        *(undefined **)*plVar1 = &UNK_144592800;
        iVar4 = *(int *)(param_1 + 0x158);
        if (iVar4 + -1 != 0) {
          func_0x0001443f745a(*plVar1,*plVar1 + 0x10,(longlong)(iVar4 + -1) << 4,param_4,puVar5,
                              uVar6);
          iVar4 = *(int *)(param_1 + 0x158);
        }
        *(int *)(param_1 + 0x158) = iVar4 + -1;
        FUN_140813730(plVar1);
        FUN_141554500(param_1,*(undefined4 *)(param_1 + 300),*(undefined4 *)(param_1 + 0x130));
      }
      return;
    }
    cVar2 = FUN_14153e550(param_1,*(int *)(param_1 + 0xe0),*(int *)(param_1 + 0xe4) + 1);
    if (cVar2 == '\0') {
      return;
    }
    iVar4 = *(int *)(param_1 + 0x130);
    uVar6 = *(undefined4 *)(param_1 + 300);
  }
  FUN_141554500(param_1,uVar6,iVar4);
  return;
}


