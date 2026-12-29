
undefined8 * FUN_141ca4b90(undefined8 *param_1,longlong param_2)

{
  longlong *plVar1;
  int *piVar2;
  longlong *plVar3;
  int iVar4;
  longlong lVar5;
  bool bVar6;
  bool bVar7;
  undefined8 *puVar8;
  undefined8 uVar9;
  undefined8 uStack_38;
  longlong *plStack_30;
  undefined4 uStack_28;
  undefined1 auStack_20 [8];
  longlong *plStack_18;
  
  if (*(int *)(param_2 + 8) < 2) {
    puVar8 = (undefined8 *)FUN_140bc6340();
    plStack_30 = (longlong *)puVar8[1];
    uVar9 = *puVar8;
    if (plStack_30 != (longlong *)0x0) {
      LOCK();
      *(int *)(plStack_30 + 1) = (int)plStack_30[1] + 1;
      UNLOCK();
    }
    bVar7 = true;
    bVar6 = false;
    uStack_28 = *(undefined4 *)(puVar8 + 2);
    puVar8 = &uStack_38;
    uStack_38 = uVar9;
  }
  else {
    puVar8 = (undefined8 *)FUN_141c89720(auStack_20);
    bVar7 = false;
    bVar6 = true;
    uVar9 = *puVar8;
  }
  *param_1 = uVar9;
  lVar5 = puVar8[1];
  param_1[1] = lVar5;
  if (lVar5 != 0) {
    LOCK();
    *(int *)(lVar5 + 8) = *(int *)(lVar5 + 8) + 1;
    UNLOCK();
  }
  *(undefined4 *)(param_1 + 2) = *(undefined4 *)(puVar8 + 2);
  if (bVar6) {
    if (plStack_18 != (longlong *)0x0) {
      LOCK();
      plVar1 = plStack_18 + 1;
      lVar5 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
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
  }
  plVar1 = plStack_30;
  if ((bVar7) && (plStack_30 != (longlong *)0x0)) {
    LOCK();
    plVar3 = plStack_30 + 1;
    lVar5 = *plVar3;
    *(int *)plVar3 = (int)*plVar3 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plStack_30)(plStack_30);
      LOCK();
      piVar2 = (int *)((longlong)plVar1 + 0xc);
      iVar4 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar4 == 1) {
        (**(code **)(*plStack_30 + 8))(plStack_30,1);
      }
    }
  }
  *(uint *)(param_1 + 2) = *(uint *)(param_1 + 2) | 0x12;
  return param_1;
}

