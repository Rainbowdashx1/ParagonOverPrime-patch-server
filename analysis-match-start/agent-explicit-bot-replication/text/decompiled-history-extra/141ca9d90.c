
undefined2 FUN_141ca9d90(longlong param_1)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  bool bVar6;
  undefined2 uVar7;
  undefined8 uVar8;
  longlong lStack_18;
  longlong *plStack_10;
  
  lVar4 = *(longlong *)(param_1 + 8);
  bVar6 = false;
  if (lVar4 == 0) {
    uVar7 = 0;
  }
  else {
    plStack_10 = *(longlong **)(param_1 + 0x10);
    if (plStack_10 != (longlong *)0x0) {
      LOCK();
      *(int *)(plStack_10 + 1) = (int)plStack_10[1] + 1;
      UNLOCK();
    }
    lStack_18 = lVar4;
    uVar8 = FUN_141cd6b70();
    uVar7 = FUN_141cd9620(uVar8,&lStack_18);
    bVar6 = true;
  }
  plVar5 = plStack_10;
  if (bVar6) {
    if (plStack_10 == (longlong *)0x0) {
      return uVar7;
    }
    LOCK();
    plVar1 = plStack_10 + 1;
    lVar4 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plStack_10)(plStack_10);
      LOCK();
      piVar2 = (int *)((longlong)plVar5 + 0xc);
      iVar3 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar5 + 8))(plVar5,1);
      }
    }
    return uVar7;
  }
  return uVar7;
}

