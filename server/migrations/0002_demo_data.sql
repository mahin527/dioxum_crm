-- 0002 demo data
-- Seed data for local development / demos (4-5 rows per table).
-- Run after 0001_init.sql.

BEGIN;

-- users
-- NOTE: password_hash values are demo placeholders, not real credentials.
INSERT INTO users (name, email, password_hash, role) VALUES
    ('Dioxum Admin',  'admin@dioxum.test',  '$2b$12$LQv3c1yqBWVHxkd0LHAkCOYz6TtxMQJqhN8/LewdBPj4J/HS.iK2i', 'admin'),
    ('Ayesha Rahman', 'ayesha@dioxum.test', '$2b$12$LQv3c1yqBWVHxkd0LHAkCOYz6TtxMQJqhN8/LewdBPj4J/HS.iK2i', 'member'),
    ('Tanvir Hossain','tanvir@dioxum.test', '$2b$12$LQv3c1yqBWVHxkd0LHAkCOYz6TtxMQJqhN8/LewdBPj4J/HS.iK2i', 'member'),
    ('Sadia Islam',   'sadia@dioxum.test',  '$2b$12$LQv3c1yqBWVHxkd0LHAkCOYz6TtxMQJqhN8/LewdBPj4J/HS.iK2i', 'member'),
    ('Rakib Ahmed',   'rakib@dioxum.test',  '$2b$12$LQv3c1yqBWVHxkd0LHAkCOYz6TtxMQJqhN8/LewdBPj4J/HS.iK2i', 'member');

-- leads
INSERT INTO leads (name, company, email, phone, source, stage, status) VALUES
    ('Nusrat Jahan',  'Nimbus Tech',     'nusrat@nimbustech.example',  '+8801711000001', 'Website',      'New',         'Active'),
    ('Imran Kabir',   'BlueWave Ltd',    'imran@bluewave.example',     '+8801711000002', 'Referral',     'Contacted',   'Active'),
    ('Farhana Akter', 'PixelForge',      'farhana@pixelforge.example', '+8801711000003', 'Social Media', 'Qualified',   'Active'),
    ('Shakib Hasan',  'GreenLeaf Co',    'shakib@greenleaf.example',   '+8801711000004', 'Email',        'Unqualified', 'Inactive'),
    ('Mim Akter',     'Orbit Solutions', 'mim@orbitsolutions.example', '+8801711000005', 'Cold Call',    'New',         'Active');

-- customers
INSERT INTO customers (name, email, company, phone, notes) VALUES
    ('Arif Chowdhury', 'arif@acme.example',      'Acme Corp',      '+8801811000001', 'Signed annual plan.'),
    ('Lamia Sultana',  'lamia@brightco.example', 'Bright Co',      '+8801811000002', 'Referred by Imran Kabir.'),
    ('Hasan Mahmud',   'hasan@zenith.example',   'Zenith Labs',    '+8801811000003', 'Prefers email contact.'),
    ('Rima Das',       'rima@corex.example',     'Corex Systems',  '+8801811000004', 'Renewal due next quarter.'),
    ('Jubayer Alam',   'jubayer@northstar.example', 'Northstar Inc', '+8801811000005', 'Key account.');

-- deals (customer_id 1-5 -> customers above)
INSERT INTO deals (name, customer_id, amount, stage, expected_close) VALUES
    ('Acme annual plan',     1, 12000.00, 'Won',         '2026-11-30'),
    ('Bright Co onboarding', 2,  8500.50, 'Negotiation', '2027-01-15'),
    ('Zenith Labs pilot',    3,  4200.00, 'Proposal',    '2027-02-01'),
    ('Corex renewal',        4, 15000.00, 'Qualified',   '2027-03-10'),
    ('Northstar expansion',  5,  9800.75, 'New',         '2027-04-20');

-- activities (created_by 1-5 -> users above)
INSERT INTO activities (title, related_to, activity_type, due_at, status, notes, created_by) VALUES
    ('Follow-up call with Nusrat',    'lead:1',     'Call',    '2027-01-02 10:00:00+06', 'Pending',   'Discuss pricing.',        2),
    ('Demo for Bright Co',            'customer:2', 'Meeting', '2027-01-03 15:00:00+06', 'Pending',   'Show reporting module.',  3),
    ('Send proposal to Zenith Labs',  'deal:3',     'Email',   '2027-01-04 09:30:00+06', 'Pending',   'Attach revised quote.',   2),
    ('Prepare renewal contract',      'deal:4',     'Task',    '2027-01-05 12:00:00+06', 'Completed', 'Sent to legal.',          4),
    ('Check in with Arif',            'customer:1', 'Call',    '2027-01-06 11:00:00+06', 'Pending',   'Post-signing check-in.',  5);

-- reports
INSERT INTO reports (title, date_from, date_to, format, created_by) VALUES
    ('Q4 2026 pipeline',  '2026-10-01', '2026-12-31', 'PDF', 1),
    ('December leads',    '2026-12-01', '2026-12-31', 'CSV', 1),
    ('Deals won in 2026', '2026-01-01', '2026-12-31', 'PDF', 2),
    ('Activities summary','2026-12-01', '2026-12-31', 'CSV', 3),
    ('Monthly revenue',   '2026-11-01', '2026-11-30', 'PDF', 1);

COMMIT;
