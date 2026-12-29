// Entry: 143d97b20
// Status: ok

/* WARNING: Removing unreachable block (ram,0x000143d95c61) */
/* WARNING: Removing unreachable block (ram,0x000143d95c6b) */

void FUN_143d97b20(longlong *param_1)

{
  longlong *plVar1;
  char cVar2;
  ushort uVar3;
  undefined2 uVar4;
  int iVar5;
  undefined4 uVar6;
  longlong lVar7;
  longlong lVar8;
  byte bVar9;
  int *piVar10;
  longlong *plVar11;
  longlong lVar12;
  int iVar13;
  longlong *plVar14;
  longlong lVar15;
  longlong lVar16;
  undefined4 uStackX_8;
  int iStackX_10;
  longlong lStackX_18;
  longlong lStack_68;
  longlong *plStack_60;
  undefined *puStack_58;
  longlong *plStack_50;
  undefined4 uStack_48;
  undefined4 uStack_44;
  
  iStackX_10 = 0;
  if (*(char *)((longlong)param_1 + 0x272) != '\0') {
    *(byte *)((longlong)param_1 + 0x273) = *(byte *)((longlong)param_1 + 0x273) | 1;
    *(undefined4 *)((longlong)param_1 + 0x284) = 0;
    if ((*(byte *)((longlong)param_1 + 0x273) & 8) != 0) {
      *(undefined4 *)((longlong)param_1 + 0x284) = 0;
    }
    cVar2 = (**(code **)(*param_1 + 0x368))();
    if (cVar2 == '\0') {
      (**(code **)(*param_1 + 0x358))(param_1,1);
    }
    if (((char)param_1[0x50] != '\0') ||
       (uVar6 = 0x38d1b717,
       0.0001 < *(float *)((longlong)param_1 + 0x284) ||
       *(float *)((longlong)param_1 + 0x284) == 0.0001)) {
      uVar6 = *(undefined4 *)((longlong)param_1 + 0x284);
    }
    func_0x0001434e4280(param_1,uVar6);
    lVar7 = param_1[0x15];
    if ((lVar7 == 0) && (lVar7 = FUN_1434d1aa0(param_1), lVar7 == 0)) {
      *(undefined4 *)((longlong)param_1 + 0x28c) = 0;
      return;
    }
    *(undefined4 *)((longlong)param_1 + 0x28c) = *(undefined4 *)(lVar7 + 0x5a0);
    return;
  }
  *(undefined1 *)((longlong)param_1 + 0x272) = 2;
  bVar9 = *(byte *)((longlong)param_1 + 0x273);
  if ((bVar9 & 0x10) == 0) {
    bVar9 = bVar9 | 0x10;
    iVar5 = (int)param_1[0x22] + -1;
    lVar7 = (longlong)iVar5;
    *(byte *)((longlong)param_1 + 0x273) = bVar9;
    if (-1 < iVar5) {
      plStack_50 = &lStack_68;
      lStackX_18 = lVar7 * 0x58;
      puStack_58 = &UNK_143d80b20;
      do {
        lVar16 = param_1[0x21] + lStackX_18;
        plVar14 = *(longlong **)(lVar16 + 0x10);
        plVar1 = plVar14 + *(int *)(lVar16 + 0x18);
        lVar12 = lStackX_18;
        for (; lStackX_18 = lVar12, plVar14 != plVar1; plVar14 = plVar14 + 1) {
          plVar11 = (longlong *)*plVar14;
          lVar12 = (ulonglong)*(ushort *)((longlong)plVar11 + 0x52) + *(longlong *)(lVar16 + 0x30);
          if ((*(byte *)(plVar11 + 0xb) & 2) != 0) {
            if ((*(byte *)((longlong)plVar11 + 0x55) & 4) == 0) {
LAB_143d97c84:
              if (plVar11 != (longlong *)0x0) {
                (**(code **)(*plVar11 + 0x2c8))(plVar11,param_1,lVar12);
              }
            }
            else {
              uVar3 = (**(code **)(*plVar11 + 0x2a8))();
              if ((uVar3 != 0) &&
                 (piVar10 = (int *)(lVar12 - ((ulonglong)uVar3 + 3 & 0xfffffffffffffffc)),
                 piVar10 != (int *)0x0)) {
                iVar5 = *piVar10;
                if ((-1 < iVar5) && (iVar5 < (int)param_1[0x26])) {
                  plVar11 = *(longlong **)(param_1[0x25] + (longlong)iVar5 * 8);
                  goto LAB_143d97c84;
                }
              }
            }
          }
          lVar12 = lStackX_18;
        }
        *(undefined4 *)(lVar16 + 0x18) = 0;
        if (*(int *)(lVar16 + 0x1c) < 0) {
          FUN_140864850(lVar16 + 0x10,0);
        }
        lStack_68 = lVar16;
        plStack_60 = param_1;
        FUN_143d86110(lVar16);
        if (*(char *)(lVar16 + 0x41) == '\x01') {
          lVar15 = *(longlong *)(lVar16 + 8);
          if (lVar15 == 0) {
LAB_143d97d3c:
            lVar15 = 0;
          }
          else {
            lVar8 = FUN_143e13880();
            if ((*(int *)(*(longlong *)(lVar15 + 0x10) + 0x38) < *(int *)(lVar8 + 0x38)) ||
               (*(longlong *)
                 (*(longlong *)(*(longlong *)(lVar15 + 0x10) + 0x30) +
                 (longlong)*(int *)(lVar8 + 0x38) * 8) != lVar8 + 0x30)) goto LAB_143d97d3c;
            if ((int)param_1[0x22] != 0) {
              uStackX_8._2_2_ = *(undefined2 *)(lVar15 + 0x50);
              uVar4 = FUN_143d86c40(param_1,lVar15);
              uStackX_8 = CONCAT22(uStackX_8._2_2_,uVar4);
              FUN_143d93960(param_1 + 0x3a,&uStackX_8);
            }
          }
          *(undefined1 *)(lVar16 + 0x41) = 2;
          uVar6 = FUN_143dc88d0(lVar15,param_1,
                                (ulonglong)*(ushort *)(lVar15 + 0x52) + *(longlong *)(lVar16 + 0x30)
                               );
          if (*(char *)(lVar16 + 0x41) == '\x02') {
            FUN_143d8fe20(param_1,lVar15,uVar6);
          }
        }
        lStackX_18 = lVar12 + -0x58;
        lVar7 = lVar7 + -1;
      } while (-1 < lVar7);
      bVar9 = *(byte *)((longlong)param_1 + 0x273);
    }
  }
  if (((bVar9 & 4) == 0) || (iStackX_10 != 0)) {
    iVar5 = 0;
    if ((int)param_1[0x22] != 0) {
      lStackX_18 = CONCAT44(lStackX_18._4_4_,2);
      uStackX_8 = 0xffffffff;
      FUN_143d82cf0(param_1,*(undefined8 *)param_1[0x21],0,&lStackX_18,&uStackX_8);
      iVar5 = (int)param_1[0x22];
    }
    iVar13 = 0;
    if (0 < iVar5) {
      do {
        FUN_143d80fa0((longlong)iVar13 * 0x58 + param_1[0x21],param_1,0);
        iVar13 = iVar13 + 1;
      } while (iVar13 < (int)param_1[0x22]);
    }
    FUN_143d94be0(param_1 + 0x21,0);
    FUN_140e07690(param_1 + 0x3a);
    *(undefined4 *)(param_1 + 0x29) = 0;
    if (*(int *)((longlong)param_1 + 0x14c) < 0) {
      FUN_140813840(param_1 + 0x28,0);
    }
    *(undefined4 *)(param_1 + 0x2b) = 0;
    if (*(int *)((longlong)param_1 + 0x15c) < 0) {
      FUN_1408647e0(param_1 + 0x2a,0);
    }
    *(uint *)((longlong)param_1 + 0x184) = *(uint *)((longlong)param_1 + 0x184) & 0xfffffff0;
    plStack_60 = (longlong *)((ulonglong)plStack_60 & 0xfffffffffffffffc);
    *(undefined4 *)(param_1 + 0x2e) = 0xffffffff;
    *(undefined4 *)(param_1 + 0x2c) = 0xffffffff;
    *(undefined4 *)((longlong)param_1 + 0x164) = 0xffffffff;
    *(undefined4 *)(param_1 + 0x2d) = 0xffffffff;
    *(undefined4 *)((longlong)param_1 + 0x174) = 0xffffffff;
    *(undefined4 *)(param_1 + 0x2f) = 0xffffffff;
    *(byte *)((longlong)param_1 + 0x273) = *(byte *)((longlong)param_1 + 0x273) & 0xc2;
    param_1[0x31] = -1;
    param_1[0x32] = 0;
    *(undefined2 *)(param_1 + 0x4e) = 0;
    param_1[0x33] = CONCAT44(uStack_44,uStack_48) & 0xfffffffffcffffff;
    param_1[0x34] = 0;
    param_1[0x35] = (longlong)plStack_60;
  }
  *(byte *)((longlong)param_1 + 0x272) = *(byte *)((longlong)param_1 + 0x272) & 0xfd;
  return;
}


