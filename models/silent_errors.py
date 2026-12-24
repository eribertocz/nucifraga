"""Transformations that run without any error and give a false result. Which checks notice them?
Invented data with known true answers. `runs` is all that a validator of syntax and types can see."""
import duckdb, polars as pl, datetime as dt
c=duckdb.connect(); q=lambda s:c.execute(s)
def frame(s):
    r=c.execute(s); names=[d[0] for d in r.description]; return pl.DataFrame(r.fetchall(),schema=names,orient="row",infer_schema_length=None)
c.execute("create table sale(id int,cust int,store int,amount decimal(12,2),sold timestamptz,code varchar)")
c.execute("set timezone='America/Bogota'")
c.execute("insert into sale select i, case when i%10=0 then null else i%7 end, i%5, 10+i%3, timestamptz '2026-03-01 00:30:00-05'+to_hours(i*7), case when i%2=0 then '007' else '7' end from range(100) t(i)")
c.execute("create table cust(cust int,name varchar,since date)"); c.execute("insert into cust select i,'c'||i,date '2026-01-01' from range(7) t(i) union all select 3,'c3 again',date '2026-02-01'")
c.execute("create table retired(cust int)"); c.execute("insert into retired values (1),(null)")
total=q("select sum(amount) from sale").fetchone()[0];
cases=[ # name, wrong, right, promised key, must keep the total?
('join repeats rows',"select s.id,s.amount,c.name from sale s left join cust c using(cust)","select s.id,s.amount,c.name from sale s left join (select * from cust qualify row_number() over(partition by cust order by since desc)=1) c using(cust)",'id',1),
('join loses rows without a customer',"select s.id,s.amount from sale s join (select distinct cust from cust) c using(cust)","select id,amount from sale",'id',1),
('NOT IN with an empty value',"select id,amount from sale where cust not in (select cust from retired)","select id,amount from sale s where not exists(select 1 from retired r where r.cust=s.cust)",'id',0),
('filter turns a left join into an inner one',"select s.id,s.amount from sale s left join (select distinct on(cust) * from cust) c using(cust) where c.since>=date '2026-01-01'","select id,amount from sale",'id',1),
('division of whole numbers',"select store, sum(amount)::int//count(*) as amount from sale group by 1","select store, sum(amount)/count(*) as amount from sale group by 1",'store',0),
('average of averages',"select avg(a) as amount,1 as k from (select cust,avg(amount) a from sale group by 1)","select avg(amount) as amount,1 as k from sale",'k',0),
('day in another time zone',"select (sold at time zone 'UTC')::date as d,sum(amount) as amount from sale group by 1","select (sold at time zone 'America/Bogota')::date as d,sum(amount) as amount from sale group by 1",'d',1),
('code read as a number',"select code::int as k,sum(amount) as amount from sale group by 1","select code as k,sum(amount) as amount from sale group by 1",'k',1),
('last row without a complete order',"select distinct on(store) store,id,amount from sale order by store, date_trunc('year',sold)","select distinct on(store) store,id,amount from sale order by store, sold desc",'store',0),
]
seen={k:0 for k in ('error','key','total','example')}
print(f"{'case':44}{'error':>6}{'key':>6}{'total':>7}{'example':>9}")
for name,w,r,key,keep in cases:
    W,R=[frame(f"select * from ({x})") for x in (w,r)]
    k=W[key].n_unique()!=W.height or W[key].null_count()>0
    t=bool(keep) and sum(W['amount'].to_list())!=total
    norm=lambda f:sorted(map(str,f.rows()))
    e=norm(W)!=norm(R)
    for a,b in zip(('key','total','example'),(k,t,e)): seen[a]+=b
    print(f"{name:44}{'no':>6}{'yes' if k else '-':>6}{'yes' if t else '-':>7}{'yes' if e else '-':>9}")
print('noticed of',len(cases),':',seen)
# the same meaning in both engines?
f=frame("select id,cust,amount from sale")
print('sum of nothing: DuckDB',c.execute('select sum(amount) from sale where false').fetchone()[0],'| Polars',f.filter(pl.lit(False))['amount'].sum())
print('join on empty values: DuckDB',c.execute('select count(*) from (select 1 from (select null::int a) x join (select null::int a) y using(a))').fetchone()[0],'| Polars',pl.DataFrame({'a':[None]},schema={'a':pl.Int32}).join(pl.DataFrame({'a':[None]},schema={'a':pl.Int32}),on='a').height)
print('empty values first when ordering: DuckDB',c.execute('select a from (values (1),(null)) t(a) order by a').fetchall()[0][0] is None,'| Polars',pl.Series([1,None]).sort()[0] is None)
print('mean of x where x is not 1 with an empty value: rows kept DuckDB',c.execute('select count(*) from (values (1),(2),(null)) t(a) where a<>1').fetchone()[0],'| Polars',pl.DataFrame({'a':[1,2,None]}).filter(pl.col('a')!=1).height)
print('division 7/2 and 7//2 and -7//2: DuckDB',c.execute('select 7/2,7//2,-7//2').fetchone(),'| Polars',pl.select(a=pl.lit(7)/2,b=pl.lit(7)//2,c=pl.lit(-7)//2).row(0))
print('versions',duckdb.__version__,pl.__version__)
