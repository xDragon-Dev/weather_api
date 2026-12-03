INSERT INTO users(id,name,email,pass_hash,role) VALUES
('5100e4e9-533f-43e9-8b25-c116dc4dfe9e', 'Test1', 'test1@gmail.com','$argon2id$v=19$m=19456,t=2,p=1$AC7svb14OKVWtYCT5eAjpw$9Zk19SQJrzf5xY3uTfYc6xG4o0WZuORtrIDzYBlaLiA', 'viewer'),
('557ccfcd-45c9-4ba1-a8a4-d8ea8688809b', 'test2', 'test2@gmail.com', '$argon2id$v=19$m=19456,t=2,p=1$Ar1car6FP0Y0P6f2UfBdZQ$t/Xx2m7JIPCTHhEVS0YFCIGN2NKQ5/qdijvKdoGH9OU', 'admin');

INSERT INTO locations(id, addr, lat, lon) VALUES 
(
    '1fd52926-3557-44ca-9f54-f4d6574d0cfa',
    'Facultad de Ciencias de la Computación BUAP, S/N, Calle 14 Sur, Universidades 3a Sección, Puebla de Zaragoza, Municipio de Puebla, Puebla, 72500, México',
    19.0050249,
    -98.2047659
),
(
    'f0e7b9fb-edd8-4062-9abf-bd90b82d9301',
    'Campus Valsequillo BUAP, Avenida Hermanos Serdán, San Pedro Zacachimalpa, Municipio de Puebla, Puebla, 72595, México',
    18.9351927,
    -98.1528173
);


INSERT INTO stations(id, location_id, code, name, is_active) VALUES 
(
    '9895eb39-b562-4db5-a97e-dc92571be9e5',
    '1fd52926-3557-44ca-9f54-f4d6574d0cfa',
    'BUAP-CU-01',
    'Estación CU BUAP',
    TRUE
),
(
    '3f4c0b0f-cad9-4938-9dfe-0877cc8808df',
    'f0e7b9fb-edd8-4062-9abf-bd90b82d9301',
    'BUAP-CU-02',
    'Estación CU2 BUAP',
    TRUE
);


INSERT INTO devices(id, station_id, serial_number, firmware_version, api_key_hash, status, installed_at, retired_at, last_heartbeat) VALUES 
(
    '7708aa1a-00ee-4869-9842-99209d50f7e1',
    '9895eb39-b562-4db5-a97e-dc92571be9e5',
    -- Alguna etiqueta pegada en la esp32
    'Device-0001',
    -- Versión de mi programa en la esp32
    '1.0.0',
    -- 'secret_api_key'
    '4695435252234ace63461903e4759fc86d5cb97f8b436247816a525e25767efe',
    --Es un ejemplo, no lo voy a usar
    'retired',
    CURRENT_TIMESTAMP,
    CURRENT_TIMESTAMP,
    CURRENT_TIMESTAMP
),
(
    '2929e4b3-02d0-48c9-9812-1c1859ea1fda',
    '3f4c0b0f-cad9-4938-9dfe-0877cc8808df',
    'Device-0002',
    -- Versión de mi programa en la esp32
    '1.0.0',
    -- 'otra_secret_api_key'
    'f3be709a63bfdf600ffe63ef654fa4ed473bc6492f117d0d97945210ac486a92',
    --Es un ejemplo, no lo voy a usar
    'retired',
    CURRENT_TIMESTAMP,
    CURRENT_TIMESTAMP,
    CURRENT_TIMESTAMP
);

INSERT INTO logs (device_id, timestamp, temp, hum, air_q) VALUES 
(
    '7708aa1a-00ee-4869-9842-99209d50f7e1',
    --Aqui creo que si tiene sentido que sea ahora
    CURRENT_TIMESTAMP,
    0.0,
    0.0,
    0.0
),
(
    '2929e4b3-02d0-48c9-9812-1c1859ea1fda',
    --Aqui creo que si tiene sentido que sea ahora
    CURRENT_TIMESTAMP,
    0.0,
    0.0,
    0.0
);

/*
c97da087-eac5-4016-b182-9e1596e6a9f6
40f35aef-5a89-4d3e-b2b0-d3eeb0c4ddd2
aa24c2ae-33a6-4fb8-81af-60d610c9f76a
18e911d7-32dd-4b43-92bc-b24361068a91
*/
