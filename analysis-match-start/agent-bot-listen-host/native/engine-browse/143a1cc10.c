// Entry: 143a1cc10
// Status: ok

/* WARNING: Removing unreachable block (ram,0x000143a4b0cb) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_143a1cc10(longlong param_1,longlong param_2,short *param_3,undefined1 param_4)

{
  longlong *plVar1;
  char cVar2;
  longlong *plVar3;
  longlong lVar4;
  longlong lVar5;
  undefined8 *puVar6;
  undefined *puVar7;
  longlong lVar8;
  int iVar9;
  longlong lVar10;
  short *psVar11;
  int iVar12;
  undefined *puVar13;
  int iVar14;
  longlong lStack_58;
  undefined1 auStack_50 [8];
  undefined *puStack_48;
  undefined8 uStack_40;
  
  plVar3 = *(longlong **)(param_1 + 0xc38);
  plVar1 = plVar3 + *(int *)(param_1 + 0xc40);
  for (; plVar3 != plVar1; plVar3 = plVar3 + 1) {
    lVar4 = *plVar3;
    if (*(longlong *)(lVar4 + 0x280) == param_2) goto LAB_143a1cc68;
  }
  lVar4 = FUN_143a075e0(_DAT_1462cb020);
LAB_143a1cc68:
  puVar6 = (undefined8 *)(lVar4 + 0xb8);
  if ((short *)*puVar6 != param_3) {
    iVar14 = 0;
    if ((param_3 == (short *)0x0) || (*param_3 == 0)) {
      iVar9 = 0;
    }
    else {
      lVar10 = -1;
      do {
        lVar10 = lVar10 + 1;
      } while (param_3[lVar10] != 0);
      iVar9 = (int)lVar10 + 1;
    }
    iVar12 = *(int *)(lVar4 + 0xc4);
    *(undefined4 *)(lVar4 + 0xc0) = 0;
    if (iVar12 != iVar9) {
      FUN_140813ba0(puVar6,iVar9);
      iVar14 = *(int *)(lVar4 + 0xc0);
      iVar12 = *(int *)(lVar4 + 0xc4);
    }
    *(int *)(lVar4 + 0xc0) = iVar14 + iVar9;
    if (iVar12 < iVar14 + iVar9) {
      FUN_1408136b0(puVar6);
    }
    if (iVar9 != 0) {
      func_0x0001443f7454(*puVar6,param_3);
    }
  }
  *(undefined1 *)(lVar4 + 200) = param_4;
  cVar2 = FUN_143a3f330(lVar4 + 0xd0,&UNK_145459770);
  if (cVar2 == '\0') {
    return;
  }
  iVar14 = *(int *)(lVar4 + 0x120) + -1;
  if (-1 < iVar14) {
    lVar10 = (longlong)*(int *)(lVar4 + 0x120) << 4;
    plVar1 = (longlong *)(lVar4 + 0x118);
    lVar8 = (longlong)iVar14 << 4;
    lStack_58 = lVar8;
    do {
      lVar5 = -1;
      do {
        lVar5 = lVar5 + 1;
      } while (*(short *)(&UNK_145459770 + lVar5 * 2) != 0);
      iVar12 = *(int *)(*plVar1 + 8 + lStack_58);
      iVar9 = iVar12 + -1;
      if (iVar12 == 0) {
        psVar11 = (short *)&DAT_1444f7a80;
        iVar9 = 0;
      }
      else {
        psVar11 = *(short **)(*plVar1 + lStack_58);
      }
      iVar12 = (int)lVar5;
      if (iVar12 < 0) {
        iVar9 = 0;
      }
      else if (iVar12 < iVar9) {
        iVar9 = iVar12;
      }
      puStack_48 = (undefined *)0x0;
      puVar13 = (undefined *)0x0;
      uStack_40 = 0;
      if (((psVar11 == (short *)0x0) || (iVar9 < 1)) || (*psVar11 == 0)) {
LAB_143a4b081:
        puVar7 = &DAT_1444f7a80;
      }
      else {
        FUN_140813ba0(&puStack_48,iVar9 + 1);
        iVar12 = (int)uStack_40 + 1 + iVar9;
        uStack_40 = CONCAT44(uStack_40._4_4_,iVar12);
        if (uStack_40._4_4_ < iVar12) {
          FUN_1408136b0(&puStack_48);
          iVar12 = (int)uStack_40;
        }
        puVar7 = puStack_48;
        FUN_141c6cfd0(puStack_48,psVar11,(longlong)iVar9 * 2);
        *(undefined2 *)(puVar7 + (longlong)iVar12 * 2 + -2) = 0;
        puVar13 = puVar7;
        if (iVar12 == 0) goto LAB_143a4b081;
      }
      iVar9 = func_0x000141c73aa0(puVar7,&UNK_145459770);
      if (puVar13 != (undefined *)0x0) {
        FUN_141ca4720(puVar13);
      }
      if (iVar9 == 0) {
        lVar5 = FUN_141d21c00(_DAT_146107918,&UNK_1453aedb0,0,0,0x146131de8);
        if (lVar5 != 0) {
          puVar6 = (undefined8 *)FUN_141d7e0a0(auStack_50,&UNK_145459770,1);
          iVar9 = FUN_141c70030(lVar5,*puVar6);
          if (0 < iVar9) {
            FUN_141d1c310(_DAT_146107918,0,0x146131de8);
          }
        }
        if (*(longlong *)(*plVar1 + lVar8) != 0) {
          FUN_141ca4720();
        }
        iVar9 = *(int *)(lVar4 + 0x120);
        iVar12 = (iVar9 - iVar14) + -1;
        if (iVar12 != 0) {
          func_0x0001443f745a(*plVar1 + lVar8,lVar10 + *plVar1,(longlong)iVar12 << 4);
          iVar9 = *(int *)(lVar4 + 0x120);
        }
        *(int *)(lVar4 + 0x120) = iVar9 + -1;
        FUN_140813730(plVar1);
      }
      lVar8 = lVar8 + -0x10;
      lVar10 = lVar10 + -0x10;
      lStack_58 = lStack_58 + -0x10;
      iVar14 = iVar14 + -1;
    } while (-1 < iVar14);
  }
  return;
}


