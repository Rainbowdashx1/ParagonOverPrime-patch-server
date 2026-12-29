// Entry: 143613940
// Status: ok

ulonglong FUN_143613940(longlong *param_1,undefined8 *param_2)

{
  longlong *plVar1;
  int *piVar2;
  char cVar3;
  int iVar4;
  longlong lVar5;
  undefined8 uVar6;
  ulonglong uVar7;
  int iVar8;
  short *psVar9;
  int iVar10;
  longlong lStack_68;
  undefined8 uStack_60;
  longlong lStack_58;
  undefined8 uStack_50;
  undefined1 auStack_48 [8];
  longlong *plStack_40;
  
  lVar5 = (**(code **)(*param_1 + 0x160))();
  if ((*(char *)(lVar5 + 0x10a) == '\x03') && ((*(byte *)(param_1 + 0x55) & 1) != 0)) {
    uVar6 = FUN_141d1eb40();
    uVar7 = FUN_141d52c70(uVar6,&UNK_1453b1068);
    if ((char)uVar7 == '\0') goto LAB_143613bb4;
  }
  uVar7 = FUN_141c45f60(param_2,&UNK_144b7ba94,1,0,0xffffffff);
  if ((((int)uVar7 == -1) &&
      (uVar7 = FUN_141c45f60(param_2,&UNK_14460f154,1,0,0xffffffff), (int)uVar7 == -1)) &&
     (uVar7 = FUN_141c45f60(param_2,&UNK_144ab9218,1,0,0xffffffff), (int)uVar7 == -1)) {
    lStack_58 = 0;
    uStack_50 = 0;
    iVar4 = FUN_141c45f60(param_2,&UNK_144aa471c,1,0,0xffffffff);
    if (iVar4 == -1) {
      FUN_140b8a880(&lStack_58,param_2);
    }
    else {
      iVar8 = *(int *)(param_2 + 1) + -1;
      if (*(int *)(param_2 + 1) == 0) {
        psVar9 = (short *)&DAT_1444f7a80;
        iVar8 = 0;
      }
      else {
        psVar9 = (short *)*param_2;
      }
      if (iVar4 < 0) {
        iVar8 = 0;
      }
      else if (iVar4 < iVar8) {
        iVar8 = iVar4;
      }
      lStack_68 = 0;
      lVar5 = 0;
      uStack_60 = 0;
      iVar4 = 0;
      iVar10 = 0;
      if (((psVar9 != (short *)0x0) && (0 < iVar8)) && (*psVar9 != 0)) {
        FUN_140813ba0(&lStack_68,iVar8 + 1);
        iVar4 = (int)uStack_60 + 1 + iVar8;
        uStack_60 = CONCAT44(uStack_60._4_4_,iVar4);
        iVar10 = uStack_60._4_4_;
        if (uStack_60._4_4_ < iVar4) {
          FUN_1408136b0(&lStack_68);
          iVar10 = uStack_60._4_4_;
          iVar4 = (int)uStack_60;
        }
        lVar5 = lStack_68;
        FUN_141c6cfd0(lStack_68,psVar9,(longlong)iVar8 * 2);
        *(undefined2 *)(lVar5 + -2 + (longlong)iVar4 * 2) = 0;
      }
      if (lStack_58 != 0) {
        FUN_141ca4720();
      }
      uStack_50 = CONCAT44(iVar10,iVar4);
      lStack_58 = lVar5;
    }
    FUN_141c89bc0(auStack_48);
    cVar3 = FUN_141c55720(&lStack_58,&DAT_1445a1520,1);
    if ((cVar3 == '\0') || (cVar3 = FUN_141dd2f50(&lStack_58,1,auStack_48), cVar3 != '\0')) {
      uVar7 = 1;
    }
    else {
      uVar7 = 0;
    }
    if (plStack_40 != (longlong *)0x0) {
      LOCK();
      plVar1 = plStack_40 + 1;
      lVar5 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plStack_40)(plStack_40);
        LOCK();
        piVar2 = (int *)((longlong)plStack_40 + 0xc);
        iVar4 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar4 == 1) {
          (**(code **)(*plStack_40 + 8))(plStack_40,1);
        }
      }
    }
    if (lStack_58 != 0) {
      FUN_141ca4720();
    }
    return uVar7;
  }
LAB_143613bb4:
  return uVar7 & 0xffffffffffffff00;
}


