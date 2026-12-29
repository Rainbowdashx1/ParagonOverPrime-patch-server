// Entry: 141746c70
// Requested addresses: 141746c70
// Status: ok

/* WARNING: Type propagation algorithm not settling */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141746c70(longlong param_1,byte param_2)

{
  ushort uVar1;
  ushort uVar2;
  char cVar3;
  char cVar4;
  byte bVar5;
  uint uVar6;
  int iVar7;
  longlong *plVar8;
  undefined8 uVar9;
  longlong lVar10;
  undefined8 *puVar11;
  ushort *puVar12;
  int iVar13;
  byte *pbVar14;
  byte *pbVar15;
  char *pcVar16;
  uint uVar17;
  int iVar18;
  int iVar19;
  longlong lVar20;
  undefined8 ***pppuVar21;
  short *psVar22;
  undefined8 ****ppppuVar23;
  undefined *puVar24;
  ulonglong uVar25;
  short *psVar26;
  byte bVar27;
  bool bVar28;
  undefined4 uVar29;
  float fVar30;
  short ****ppppsStackX_18;
  undefined8 uStackX_20;
  undefined8 ****ppppuStack_d8;
  undefined8 uStack_d0;
  ushort **ppuStack_c8;
  undefined8 uStack_c0;
  short ***pppsStack_b8;
  undefined8 uStack_b0;
  undefined8 ***pppuStack_a8;
  int iStack_a0;
  ushort *puStack_98;
  undefined8 uStack_90;
  ushort ***pppuStack_88;
  short *psStack_80;
  undefined8 uStack_78;
  undefined8 uStack_70;
  ulonglong uStack_68;
  longlong alStack_60 [2];
  undefined8 *puStack_50;
  
  uVar25 = 0;
  ppppsStackX_18 = (short ****)((ulonglong)ppppsStackX_18 & 0xffffffff00000000);
  if (_DAT_146107918 == 0) {
    return;
  }
  plVar8 = (longlong *)FUN_141b237f0();
  lVar20 = plVar8[0x23];
  if (lVar20 == 0) {
    (**(code **)(*plVar8 + 0x3a0))(plVar8);
    lVar20 = plVar8[0x23];
    if (lVar20 == 0) goto LAB_1417471cc;
  }
  iVar13 = *(int *)(lVar20 + 0xc);
  if (iVar13 < _DAT_1461958d4) {
    uVar17 = iVar13 >> 0x1f & 0xffff;
    uVar6 = iVar13 + uVar17;
    lVar10 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar6 >> 0x10) * 8) +
             (longlong)(int)((uVar6 & 0xffff) - uVar17) * 0x18;
  }
  else {
    lVar10 = 0;
  }
  if ((*(uint *)(lVar10 + 8) >> 0x1d & 1) == 0) {
    ppppsStackX_18 = (short ****)&pppuStack_a8;
    uStackX_20 = (short ****)&ppppuStack_d8;
    pppuStack_88 = &ppuStack_c8;
    uVar9 = FUN_140805450(&pppuStack_a8,lVar20 + 0x370);
    ppppuStack_d8 = (undefined8 ****)0x0;
    uStack_d0 = 0;
    FUN_140813ba0(&ppppuStack_d8,0x15);
    iVar13 = (int)uStack_d0 + 0x15;
    uStack_d0 = CONCAT44(uStack_d0._4_4_,iVar13);
    if (uStack_d0._4_4_ < iVar13) {
      FUN_1408136b0(&ppppuStack_d8);
    }
    FUN_141c6cfd0(ppppuStack_d8,&UNK_144bb6500,0x2a);
    ppuStack_c8 = (ushort **)0x0;
    uStack_c0 = 0;
    FUN_140813ba0(&ppuStack_c8,0x12);
    iVar13 = (int)uStack_c0 + 0x12;
    uStack_c0 = CONCAT44(uStack_c0._4_4_,iVar13);
    if (uStack_c0._4_4_ < iVar13) {
      FUN_1408136b0(&ppuStack_c8);
    }
    FUN_141c6cfd0(ppuStack_c8,&UNK_144bb6530,0x24);
    FUN_14172d620(param_1,&ppuStack_c8,&ppppuStack_d8,uVar9);
    ppppsStackX_18 = (short ****)&pppuStack_a8;
    uStackX_20 = (short ****)&ppppuStack_d8;
    pppuStack_88 = &ppuStack_c8;
    uVar9 = FUN_140805450(&pppuStack_a8,lVar20 + 0x380);
    ppppuStack_d8 = (undefined8 ****)0x0;
    uStack_d0 = 0;
    FUN_140813ba0(&ppppuStack_d8,0x1a);
    iVar13 = (int)uStack_d0 + 0x1a;
    uStack_d0 = CONCAT44(uStack_d0._4_4_,iVar13);
    if (uStack_d0._4_4_ < iVar13) {
      FUN_1408136b0(&ppppuStack_d8);
    }
    FUN_141c6cfd0(ppppuStack_d8,&UNK_144bb66c0,0x34);
    ppuStack_c8 = (ushort **)0x0;
    uStack_c0 = 0;
    FUN_140813ba0(&ppuStack_c8,0x12);
    iVar13 = (int)uStack_c0 + 0x12;
    uStack_c0 = CONCAT44(uStack_c0._4_4_,iVar13);
    if (uStack_c0._4_4_ < iVar13) {
      FUN_1408136b0(&ppuStack_c8);
    }
    FUN_141c6cfd0(ppuStack_c8,&UNK_144bb6530,0x24);
    FUN_14172d620(param_1,&ppuStack_c8,&ppppuStack_d8,uVar9);
    ppppsStackX_18 = (short ****)&pppuStack_a8;
    uStackX_20 = (short ****)&ppppuStack_d8;
    pppuStack_88 = &ppuStack_c8;
    uVar9 = FUN_140805450(&pppuStack_a8,lVar20 + 0x390);
    ppppuStack_d8 = (undefined8 ****)0x0;
    uStack_d0 = 0;
    FUN_140813ba0(&ppppuStack_d8,0x19);
    iVar13 = (int)uStack_d0 + 0x19;
    uStack_d0 = CONCAT44(uStack_d0._4_4_,iVar13);
    if (uStack_d0._4_4_ < iVar13) {
      FUN_1408136b0(&ppppuStack_d8);
    }
    FUN_141c6cfd0(ppppuStack_d8,&UNK_144bb66f8,0x32);
    ppuStack_c8 = (ushort **)0x0;
    uStack_c0 = 0;
    FUN_140813ba0(&ppuStack_c8,0x12);
    iVar13 = (int)uStack_c0 + 0x12;
    uStack_c0 = CONCAT44(uStack_c0._4_4_,iVar13);
    if (uStack_c0._4_4_ < iVar13) {
      FUN_1408136b0(&ppuStack_c8);
    }
    FUN_141c6cfd0(ppuStack_c8,&UNK_144bb6530,0x24);
    FUN_14172d620(param_1,&ppuStack_c8,&ppppuStack_d8,uVar9);
    ppppsStackX_18 = (short ****)&pppuStack_a8;
    uStackX_20 = (short ****)&ppppuStack_d8;
    pppuStack_88 = &ppuStack_c8;
    uVar9 = FUN_140805450(&pppuStack_a8,lVar20 + 0x3a0);
    ppppuStack_d8 = (undefined8 ****)0x0;
    uStack_d0 = 0;
    FUN_140813ba0(&ppppuStack_d8,0x19);
    iVar13 = (int)uStack_d0 + 0x19;
    uStack_d0 = CONCAT44(uStack_d0._4_4_,iVar13);
    if (uStack_d0._4_4_ < iVar13) {
      FUN_1408136b0(&ppppuStack_d8);
    }
    FUN_141c6cfd0(ppppuStack_d8,&UNK_144bb6730,0x32);
    ppuStack_c8 = (ushort **)0x0;
    uStack_c0 = 0;
    FUN_140813ba0(&ppuStack_c8,0x12);
    iVar13 = (int)uStack_c0 + 0x12;
    uStack_c0 = CONCAT44(uStack_c0._4_4_,iVar13);
    if (uStack_c0._4_4_ < iVar13) {
      FUN_1408136b0(&ppuStack_c8);
    }
    FUN_141c6cfd0(ppuStack_c8,&UNK_144bb6530,0x24);
    FUN_14172d620(param_1,&ppuStack_c8,&ppppuStack_d8,uVar9);
    ppppsStackX_18 = (short ****)&pppuStack_a8;
    uStackX_20 = (short ****)&ppppuStack_d8;
    pppuStack_88 = &ppuStack_c8;
    uVar9 = FUN_140805450(&pppuStack_a8,lVar20 + 0x3b0);
    ppppuStack_d8 = (undefined8 ****)0x0;
    uStack_d0 = 0;
    FUN_140813ba0(&ppppuStack_d8,0x19);
    iVar13 = (int)uStack_d0 + 0x19;
    uStack_d0 = CONCAT44(uStack_d0._4_4_,iVar13);
    if (uStack_d0._4_4_ < iVar13) {
      FUN_1408136b0(&ppppuStack_d8);
    }
    FUN_141c6cfd0(ppppuStack_d8,&UNK_144bb6768,0x32);
    ppuStack_c8 = (ushort **)0x0;
    uStack_c0 = 0;
    FUN_140813ba0(&ppuStack_c8,0x12);
    iVar13 = (int)uStack_c0 + 0x12;
    uStack_c0 = CONCAT44(uStack_c0._4_4_,iVar13);
    if (uStack_c0._4_4_ < iVar13) {
      FUN_1408136b0(&ppuStack_c8);
    }
    FUN_141c6cfd0(ppuStack_c8,&UNK_144bb6530,0x24);
    FUN_14172d620(param_1,&ppuStack_c8,&ppppuStack_d8,uVar9);
    ppppsStackX_18 = (short ****)&pppuStack_a8;
    uStackX_20 = (short ****)&ppppuStack_d8;
    pppuStack_88 = &ppuStack_c8;
    uVar9 = FUN_140805450(&pppuStack_a8,lVar20 + 0x3c0);
    ppppuStack_d8 = (undefined8 ****)0x0;
    uStack_d0 = 0;
    FUN_140813ba0(&ppppuStack_d8,0x17);
    iVar13 = (int)uStack_d0 + 0x17;
    uStack_d0 = CONCAT44(uStack_d0._4_4_,iVar13);
    if (uStack_d0._4_4_ < iVar13) {
      FUN_1408136b0(&ppppuStack_d8);
    }
    FUN_141c6cfd0(ppppuStack_d8,&UNK_144bb67a0,0x2e);
    ppuStack_c8 = (ushort **)0x0;
    uStack_c0 = 0;
    FUN_140813ba0(&ppuStack_c8,0x12);
    iVar13 = (int)uStack_c0 + 0x12;
    uStack_c0 = CONCAT44(uStack_c0._4_4_,iVar13);
    if (uStack_c0._4_4_ < iVar13) {
      FUN_1408136b0(&ppuStack_c8);
    }
    FUN_141c6cfd0(ppuStack_c8,&UNK_144bb6530,0x24);
    FUN_14172d620(param_1,&ppuStack_c8,&ppppuStack_d8,uVar9);
  }
LAB_1417471cc:
  cVar3 = FUN_141a66ad0(param_1);
  ppppsStackX_18 = (short ****)CONCAT71(ppppsStackX_18._1_7_,cVar3);
  bVar27 = 1;
  fVar30 = 0.0;
LAB_1417471f0:
  cVar4 = func_0x000141739b10(param_1,bVar27);
  if ((cVar4 != '\0') &&
     ((((cVar3 == '\0' || (0x39 < (byte)(bVar27 + 0xab))) && (bVar27 != 1)) &&
      ((param_2 == 0 || (bVar5 = func_0x0001417318d0(param_1,bVar27), bVar5 == param_2)))))) {
    FUN_141a9c610();
    uVar9 = FUN_141a9c610();
    func_0x000141e329b0(uVar9,&pppuStack_88,(ulonglong)bVar27);
    FUN_141d8d130(&pppuStack_88,&pppuStack_a8);
    uStackX_20 = (short ****)(CONCAT44(uStackX_20._4_4_,(int)uVar25) | 2);
    pppuVar21 = (undefined8 ***)&DAT_1444f7a80;
    if (iStack_a0 != 0) {
      pppuVar21 = pppuStack_a8;
    }
    psVar26 = (short *)0x0;
    psStack_80 = (short *)0x0;
    iVar13 = 0;
    uStack_78 = 0;
    if ((pppuVar21 != (undefined8 ***)0x0) && (*(short *)pppuVar21 != 0)) {
      lVar20 = -1;
      do {
        lVar20 = lVar20 + 1;
      } while (*(short *)((longlong)pppuVar21 + lVar20 * 2) != 0);
      iVar18 = (int)lVar20 + 1;
      iVar19 = 0;
      iVar7 = iVar13;
      if (0 < iVar18) {
        FUN_140813ba0(&psStack_80,iVar18);
        iVar19 = uStack_78._4_4_;
        iVar7 = (int)uStack_78;
      }
      iVar13 = iVar7 + iVar18;
      uStack_78 = CONCAT44(uStack_78._4_4_,iVar13);
      if (iVar19 < iVar13) {
        FUN_1408136b0(&psStack_80,iVar7);
        iVar13 = (int)uStack_78;
      }
      psVar26 = psStack_80;
      FUN_141c6cfd0(psStack_80,pppuVar21,(longlong)iVar18 * 2);
    }
    pbVar15 = (byte *)0x0;
    if (pppuStack_a8 != (undefined8 ***)0x0) {
      FUN_141ca4720();
    }
    if (*(int *)(param_1 + 0x350) != *(int *)(param_1 + 0x37c)) {
      lVar20 = param_1 + 0x380;
      if (*(longlong *)(param_1 + 0x388) != 0) {
        lVar20 = *(longlong *)(param_1 + 0x388);
      }
      iVar19 = *(int *)(lVar20 + ((longlong)*(int *)(param_1 + 0x390) - 1U & (ulonglong)bVar27) * 4)
      ;
      if (iVar19 != -1) {
        lVar20 = *(longlong *)(param_1 + 0x348);
        iVar7 = iVar19;
        do {
          if (*(byte *)((longlong)iVar7 * 0x38 + lVar20) == bVar27) {
            puStack_50 = &uStack_70;
            ppuStack_c8 = &puStack_98;
            ppppuStack_d8 = (undefined8 ****)&pppsStack_b8;
            goto LAB_141747390;
          }
          iVar7 = *(int *)((longlong)iVar7 * 0x38 + 0x30 + lVar20);
        } while (iVar7 != -1);
      }
    }
    goto LAB_141747524;
  }
  goto LAB_1417475b4;
  while (iVar19 = *(int *)(pbVar14 + 0x30), iVar19 != -1) {
LAB_141747390:
    pbVar14 = (byte *)((longlong)iVar19 * 0x38 + lVar20);
    if (*pbVar14 == bVar27) goto LAB_1417473aa;
  }
  pbVar14 = pbVar15;
LAB_1417473aa:
  puVar11 = (undefined8 *)FUN_14174d410(pbVar14 + 8,alStack_60);
  if (*(int *)(puVar11 + 1) == 0) {
    psVar22 = (short *)&DAT_1444f7a80;
  }
  else {
    psVar22 = (short *)*puVar11;
  }
  uStack_70 = 0;
  uStack_68 = 0;
  if ((psVar22 != (short *)0x0) && (*psVar22 != 0)) {
    lVar20 = -1;
    do {
      lVar20 = lVar20 + 1;
    } while (psVar22[lVar20] != 0);
    iVar19 = (int)lVar20 + 1;
    pbVar14 = pbVar15;
    if (0 < iVar19) {
      FUN_140813ba0(&uStack_70,iVar19);
      pbVar15 = (byte *)(uStack_68 >> 0x20);
      pbVar14 = (byte *)(uStack_68 & 0xffffffff);
    }
    iVar7 = (int)pbVar14 + iVar19;
    uStack_68 = CONCAT44(uStack_68._4_4_,iVar7);
    if ((int)pbVar15 < iVar7) {
      FUN_1408136b0(&uStack_70);
    }
    FUN_141c6cfd0(uStack_70,psVar22,(longlong)iVar19 * 2);
  }
  uStack_90._0_4_ = 0;
  psVar22 = (short *)&DAT_1444f7a80;
  if (iVar13 != 0) {
    psVar22 = psVar26;
  }
  puStack_98 = (ushort *)0x0;
  uStack_90 = 0;
  if ((psVar22 != (short *)0x0) && (*psVar22 != 0)) {
    lVar20 = -1;
    do {
      lVar20 = lVar20 + 1;
    } while (psVar22[lVar20] != 0);
    iVar19 = (int)lVar20 + 1;
    iVar13 = (int)uStack_90;
    if (0 < iVar19) {
      FUN_140813ba0(&puStack_98,iVar19);
      iVar13 = uStack_90._4_4_;
    }
    iVar7 = (int)uStack_90 + iVar19;
    uStack_90 = CONCAT44(uStack_90._4_4_,iVar7);
    if (iVar13 < iVar7) {
      FUN_1408136b0(&puStack_98);
    }
    FUN_141c6cfd0(puStack_98,psVar22,(longlong)iVar19 * 2);
  }
  pppsStack_b8 = (short ***)0x0;
  uStack_b0 = 0;
  FUN_140813ba0(&pppsStack_b8,0x12);
  iVar13 = (int)uStack_b0 + 0x12;
  uStack_b0 = CONCAT44(uStack_b0._4_4_,iVar13);
  if (uStack_b0._4_4_ < iVar13) {
    FUN_1408136b0(&pppsStack_b8);
  }
  FUN_141c6cfd0(pppsStack_b8,&UNK_144bb6530,0x24);
  FUN_14172d620(param_1,&pppsStack_b8,&puStack_98,&uStack_70);
  if (alStack_60[0] != 0) {
    FUN_141ca4720();
  }
LAB_141747524:
  if (bVar27 == 0x2a) {
    uVar29 = func_0x000141538480(param_1,0x2a);
    FUN_141a72250(uVar29);
  }
  else if (((bVar27 == 0x97) && (cVar3 = func_0x000141739b10(param_1,0x97), cVar3 != '\0')) &&
          (cVar3 = func_0x000141739b10(param_1,0x98), cVar3 != '\0')) {
    cVar3 = func_0x000141538480(param_1,0x97);
    if (cVar3 == '\0') {
      uVar29 = 0;
    }
    else {
      uVar29 = FUN_141737310(param_1,0x98);
    }
    FUN_1431902d0(cVar3,uVar29,0,0);
  }
  if (psVar26 != (short *)0x0) {
    FUN_141ca4720(psVar26);
  }
  uVar25 = (ulonglong)uStackX_20 & 0xffffffff;
  cVar3 = (char)ppppsStackX_18;
LAB_1417475b4:
  bVar27 = bVar27 + 1;
  if (0x9b < bVar27) goto code_r0x0001417475c1;
  goto LAB_1417471f0;
code_r0x0001417475c1:
  if (param_2 < 2) {
    FUN_14172f780(param_1,&pppuStack_a8);
    pppuVar21 = pppuStack_a8;
    ppppsStackX_18 = &pppsStack_b8;
    pppsStack_b8 = (short ***)0x0;
    uStack_b0 = CONCAT44(uStack_b0._4_4_,iStack_a0);
    if (iStack_a0 == 0) {
      uStack_b0 = 0;
    }
    else {
      FUN_1408132f0(&pppsStack_b8,iStack_a0,0);
      func_0x0001443f7454(pppsStack_b8,pppuVar21,(longlong)iStack_a0 * 2);
    }
    cVar3 = FUN_141942210(&pppsStack_b8);
    if ((cVar3 != '\0') && (lVar20 = FUN_1414e0350(param_1), lVar20 != 0)) {
      iVar13 = *(int *)(lVar20 + 0xc);
      if (iVar13 < _DAT_1461958d4) {
        uVar17 = iVar13 >> 0x1f & 0xffff;
        uVar6 = iVar13 + uVar17;
        lVar10 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar6 >> 0x10) * 8) +
                 (longlong)(int)((uVar6 & 0xffff) - uVar17) * 0x18;
      }
      else {
        lVar10 = 0;
      }
      if ((*(uint *)(lVar10 + 8) >> 0x1d & 1) == 0) {
        FUN_141500190(lVar20);
      }
    }
    if (pppuStack_a8 != (undefined8 ***)0x0) {
      FUN_141ca4720();
    }
    if (param_2 != 0) goto LAB_14174769e;
LAB_1417476a8:
    if ((_DAT_1462cb020 != 0) && (plVar8 = (longlong *)FUN_143a0de60(), plVar8 != (longlong *)0x0))
    {
      iVar13 = *(int *)((longlong)plVar8 + 0xc);
      if (iVar13 < _DAT_1461958d4) {
        uVar17 = iVar13 >> 0x1f & 0xffff;
        uVar6 = iVar13 + uVar17;
        lVar20 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar6 >> 0x10) * 8) +
                 (longlong)(int)((uVar6 & 0xffff) - uVar17) * 0x18;
      }
      else {
        lVar20 = 0;
      }
      if ((*(uint *)(lVar20 + 8) >> 0x1d & 1) == 0) {
        puVar11 = (undefined8 *)FUN_141737160(param_1,&ppppsStackX_18);
        func_0x000143631990(plVar8,*puVar11);
        uVar29 = func_0x000141538480(param_1,0x14);
        func_0x000143630da0(plVar8,uVar29);
        if (*(int *)(param_1 + 0x350) != *(int *)(param_1 + 0x37c)) {
          lVar20 = param_1 + 0x380;
          if (*(longlong *)(param_1 + 0x388) != 0) {
            lVar20 = *(longlong *)(param_1 + 0x388);
          }
          iVar13 = *(int *)(lVar20 + (ulonglong)(*(int *)(param_1 + 0x390) - 1U & 0x16) * 4);
          if (iVar13 != -1) {
            lVar20 = *(longlong *)(param_1 + 0x348);
            iVar19 = iVar13;
            do {
              if (*(char *)((longlong)iVar19 * 0x38 + lVar20) == '\x16') goto LAB_1417477a0;
              iVar19 = *(int *)((longlong)iVar19 * 0x38 + 0x30 + lVar20);
            } while (iVar19 != -1);
          }
        }
        goto LAB_1417477c2;
      }
    }
    goto LAB_141747845;
  }
LAB_14174769e:
  if (param_2 == 2) goto LAB_1417476a8;
LAB_14174784a:
  if (param_2 == 3) goto LAB_141747850;
LAB_14174785d:
  if ((byte)(param_2 - 4) < 2) goto LAB_141747867;
  goto LAB_14174786f;
  while (iVar13 = *(int *)(pcVar16 + 0x30), iVar13 != -1) {
LAB_1417477a0:
    pcVar16 = (char *)((longlong)iVar13 * 0x38 + lVar20);
    if (*pcVar16 == '\x16') goto LAB_1417477ba;
  }
  pcVar16 = (char *)0x0;
LAB_1417477ba:
  fVar30 = (float)*(int *)(pcVar16 + 0x18);
LAB_1417477c2:
  func_0x000143630d90(plVar8,fVar30);
  if (*(int *)(param_1 + 0x1c0) != *(int *)(param_1 + 0x1ec)) {
    lVar20 = param_1 + 0x1f0;
    if (*(longlong *)(param_1 + 0x1f8) != 0) {
      lVar20 = *(longlong *)(param_1 + 0x1f8);
    }
    iVar13 = *(int *)(lVar20 + (ulonglong)(*(int *)(param_1 + 0x200) - 1U & 0x17) * 4);
    if (iVar13 != -1) {
      lVar20 = *(longlong *)(param_1 + 0x1b8);
      do {
        if (*(char *)(lVar20 + (longlong)iVar13 * 0x30) == '\x17') {
          iVar13 = func_0x000141538480(param_1,CONCAT71((int7)((ulonglong)lVar20 >> 8),0x17));
          bVar28 = iVar13 != 0;
          goto LAB_14174782f;
        }
        iVar13 = *(int *)(lVar20 + 0x28 + (longlong)iVar13 * 0x30);
      } while (iVar13 != -1);
    }
  }
  bVar28 = false;
LAB_14174782f:
  func_0x000141e26dd0(plVar8,bVar28);
  (**(code **)(*plVar8 + 0x270))(plVar8,0);
LAB_141747845:
  if (param_2 != 0) goto LAB_14174784a;
LAB_141747850:
  FUN_141722900(param_1);
  if (param_2 != 0) goto LAB_14174785d;
LAB_141747867:
  FUN_141744950(param_1);
LAB_14174786f:
  ppppsStackX_18 = (short ****)&ppppuStack_d8;
  ppppuStack_d8 = (undefined8 ****)0x0;
  uStack_d0 = 0;
  FUN_140813ba0(&ppppuStack_d8,0x10);
  iVar13 = (int)uStack_d0 + 0x10;
  uStack_d0 = CONCAT44(uStack_d0._4_4_,iVar13);
  if (uStack_d0._4_4_ < iVar13) {
    FUN_1408136b0(&ppppuStack_d8);
  }
  FUN_141c6cfd0(ppppuStack_d8,&UNK_144bb6650,0x20);
  ppppsStackX_18 = (short ****)&ppppuStack_d8;
  ppppuVar23 = (undefined8 ****)&DAT_1444f7a80;
  if ((int)uStack_d0 != 0) {
    ppppuVar23 = ppppuStack_d8;
  }
  func_0x000141d2e940(_DAT_146107918,*(undefined8 *)(param_1 + 0xc0),ppppuVar23,
                      *(undefined1 *)(param_1 + 0x70),0x146131de8);
  if (ppppuStack_d8 != (undefined8 ****)0x0) {
    FUN_141ca4720();
  }
  if (*(int *)(param_1 + 0x90) == 0) {
    puVar24 = &DAT_1444f7a80;
  }
  else {
    puVar24 = *(undefined **)(param_1 + 0x88);
  }
  FUN_141d2ef00(_DAT_146107918,*(undefined8 *)(param_1 + 0xc0),&UNK_144bb6670,puVar24,0x146131de8);
  ppppsStackX_18 = (short ****)&ppppuStack_d8;
  ppppuStack_d8 = (undefined8 ****)0x0;
  uStack_d0 = 0;
  FUN_140813ba0(&ppppuStack_d8,10);
  iVar13 = (int)uStack_d0 + 10;
  uStack_d0 = CONCAT44(uStack_d0._4_4_,iVar13);
  if (uStack_d0._4_4_ < iVar13) {
    FUN_1408136b0(&ppppuStack_d8);
  }
  FUN_141c6cfd0(ppppuStack_d8,&UNK_144bb6690,0x14);
  ppppsStackX_18 = (short ****)&ppppuStack_d8;
  ppppuVar23 = (undefined8 ****)&DAT_1444f7a80;
  if ((int)uStack_d0 != 0) {
    ppppuVar23 = ppppuStack_d8;
  }
  func_0x000141d2e940(_DAT_146107918,*(undefined8 *)(param_1 + 0xc0),ppppuVar23,
                      *(undefined1 *)(param_1 + 0x38),0x146131de8);
  if (ppppuStack_d8 != (undefined8 ****)0x0) {
    FUN_141ca4720();
  }
  ppppsStackX_18 = (short ****)&ppppuStack_d8;
  ppppuStack_d8 = (undefined8 ****)0x0;
  uStack_d0 = 0;
  FUN_140813ba0(&ppppuStack_d8,9);
  iVar13 = (int)uStack_d0 + 9;
  uStack_d0 = CONCAT44(uStack_d0._4_4_,iVar13);
  if (uStack_d0._4_4_ < iVar13) {
    FUN_1408136b0(&ppppuStack_d8);
  }
  FUN_141c6cfd0(ppppuStack_d8,&UNK_144bb66a8,0x12);
  ppppsStackX_18 = (short ****)&ppppuStack_d8;
  ppppuVar23 = (undefined8 ****)&DAT_1444f7a80;
  if ((int)uStack_d0 != 0) {
    ppppuVar23 = ppppuStack_d8;
  }
  func_0x000141d2e940(_DAT_146107918,*(undefined8 *)(param_1 + 0xc0),ppppuVar23,
                      *(undefined1 *)(param_1 + 0x39),0x146131de8);
  if (ppppuStack_d8 != (undefined8 ****)0x0) {
    FUN_141ca4720();
  }
  FUN_141747c20(param_1);
  FUN_141d1c310(_DAT_146107918,0,0x146131de8);
  cVar3 = FUN_141a66ad0(param_1);
  if (cVar3 != '\0') {
    FUN_141730310(param_1,param_1 + 0x2a8,0xffffffff);
    uVar9 = FUN_14152e650(param_1);
    FUN_14155f6d0(uVar9,param_1);
  }
  FUN_140be68a0(param_1 + 0x28,0);
  lVar20 = FUN_1414e04a0(param_1);
  if (lVar20 == 0) goto LAB_141747be9;
  FUN_141732f50(param_1,&puStack_98,1);
  if ((int)uStack_90 < 2) {
LAB_141747b51:
    bVar28 = false;
  }
  else {
    plVar8 = (longlong *)FUN_1414dbbd0(lVar20,alStack_60);
    uVar25 = (ulonglong)((uint)uVar25 | 1);
    iVar13 = (int)uStack_90;
    if (iVar13 == (int)plVar8[1]) {
      if (iVar13 < 2) goto LAB_141747b51;
      puVar12 = puStack_98;
      do {
        uVar1 = *puVar12;
        uVar2 = *(ushort *)((longlong)puVar12 + (*plVar8 - (longlong)puStack_98));
        if (uVar1 != uVar2) break;
        puVar12 = puVar12 + 1;
      } while (uVar2 != 0);
      bVar28 = uVar1 == uVar2;
    }
    else {
      bVar28 = iVar13 + (int)plVar8[1] == 1;
    }
    if (bVar28) goto LAB_141747b51;
    bVar28 = true;
  }
  if (((uVar25 & 1) != 0) && (alStack_60[0] != 0)) {
    FUN_141ca4720();
  }
  if (bVar28) {
    uVar9 = func_0x00014153d070(param_1);
    FUN_141553440(uVar9);
    uVar9 = func_0x000141445560(param_1);
    FUN_1414519d0(uVar9);
    puVar12 = puStack_98;
    ppppsStackX_18 = &pppsStack_b8;
    pppsStack_b8 = (short ***)0x0;
    iVar13 = (int)uStack_90;
    uStack_b0 = CONCAT44(uStack_b0._4_4_,iVar13);
    if (iVar13 == 0) {
      uStack_b0 = uStack_90 & 0xffffffff;
    }
    else {
      FUN_1408132f0(&pppsStack_b8,uStack_90 & 0xffffffff,0);
      func_0x0001443f7454(pppsStack_b8,puVar12,(longlong)iVar13 * 2);
    }
    FUN_141500b00(lVar20,&pppsStack_b8);
  }
  if (puStack_98 != (ushort *)0x0) {
    FUN_141ca4720();
  }
LAB_141747be9:
  uVar9 = func_0x0001414a7540(param_1);
  FUN_1414c92c0(uVar9,1);
  return;
}


