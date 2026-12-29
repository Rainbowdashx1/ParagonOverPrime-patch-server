// Entry: 141a083a0
// Requested addresses: 141a08470
// Status: ok

void FUN_141a083a0(longlong param_1)

{
  longlong *plVar1;
  int *piVar2;
  longlong lVar3;
  int iVar4;
  undefined8 uVar5;
  undefined8 uStack_48;
  undefined8 uStack_40;
  undefined8 uStack_38;
  longlong *plStack_30;
  undefined4 uStack_28;
  undefined8 uStack_20;
  longlong *plStack_18;
  undefined4 uStack_10;
  
  FUN_1415afe00(*(undefined8 *)(param_1 + 0x298),3);
  FUN_1415afe00(*(undefined8 *)(param_1 + 0x290),3);
  uStack_48 = 0;
  uStack_40 = 0;
  FUN_140813ba0(&uStack_48,0x17);
  iVar4 = (int)uStack_40 + 0x17;
  uStack_40 = CONCAT44(uStack_40._4_4_,iVar4);
  if (uStack_40._4_4_ < iVar4) {
    FUN_1408136b0(&uStack_48);
  }
  FUN_141c6cfd0(uStack_48,&UNK_144bea4e8,0x2e);
  FUN_141a5c230(&uStack_20,&uStack_48);
  uStack_38 = uStack_20;
  plStack_30 = plStack_18;
  if (plStack_18 != (longlong *)0x0) {
    LOCK();
    *(int *)(plStack_18 + 1) = (int)plStack_18[1] + 1;
    UNLOCK();
  }
  uStack_28 = uStack_10;
  FUN_1415afe50(*(undefined8 *)(param_1 + 0x298),&uStack_38);
  uVar5 = FUN_1414e04a0(param_1);
  FUN_1414fb490(uVar5);
  if (plStack_18 != (longlong *)0x0) {
    LOCK();
    plVar1 = plStack_18 + 1;
    lVar3 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar3 == 1) {
      (**(code **)*plStack_18)(plStack_18);
      LOCK();
      piVar2 = (int *)((longlong)plStack_18 + 0xc);
      iVar4 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar4 == 1) {
        (**(code **)(*plStack_18 + 8))(plStack_18,1);
      }
    }
  }
  return;
}


